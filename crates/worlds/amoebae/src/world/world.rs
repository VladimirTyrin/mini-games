use mg_core::CoreRng;

use crate::grid::PointGrid;
use crate::model::{CellId, Hue, Mass, PlayerSlot, Tick, WorldPoint};
use crate::tuning::{
    CELL_CAPACITY, FOOD_TARGET, MAX_EJECTED, MAX_PEOPLE, MAX_PLAYERS, MAX_VIRUSES,
    TARGET_POPULATION,
};
use crate::world::{
    Cell, CellFate, Ejected, Food, Life, PieceList, Player, PlayerInfo, PlayerKind, PlayerKindInfo,
    RespawnRefusal, Steering, Targets, Virus, WorldEvent, WorldFull,
};

/// The whole world. Every collection is allocated to its limit up front.
#[derive(Debug)]
pub struct World {
    pub(crate) tick: Tick,
    pub(crate) rng: CoreRng,
    pub(crate) targets: Targets,
    pub(crate) players: Vec<Option<Player>>,
    pub(crate) cells: Vec<Cell>,
    pub(crate) food: Vec<Food>,
    pub(crate) ejected: Vec<Ejected>,
    pub(crate) viruses: Vec<Virus>,
    pub(crate) pieces: Vec<PieceList>,
    pub(crate) cell_grid: PointGrid,
    pub(crate) food_grid: PointGrid,
    pub(crate) ejected_grid: PointGrid,
    /// The radius of the biggest cell, so a query for centres can reach every cell that
    /// touches an area.
    pub(crate) largest_radius: f32,
    pub(crate) events: Vec<WorldEvent>,
    pub(crate) next_cell_id: u32,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self::with_targets(seed, Targets::FULL)
    }

    pub(crate) fn with_targets(seed: u64, targets: Targets) -> Self {
        let mut world = Self {
            tick: Tick(0),
            rng: CoreRng::new(seed),
            targets,
            players: vec![None; MAX_PLAYERS],
            cells: Vec::with_capacity(CELL_CAPACITY),
            food: Vec::with_capacity(FOOD_TARGET),
            ejected: Vec::with_capacity(MAX_EJECTED),
            viruses: Vec::with_capacity(MAX_VIRUSES),
            pieces: vec![PieceList::EMPTY; MAX_PLAYERS],
            cell_grid: PointGrid::with_capacity(CELL_CAPACITY),
            food_grid: PointGrid::with_capacity(FOOD_TARGET),
            ejected_grid: PointGrid::with_capacity(MAX_EJECTED),
            largest_radius: 0.0,
            // Joins, leaves and deaths of every player could all land between two clears.
            events: Vec::with_capacity(MAX_PLAYERS * 4),
            next_cell_id: 0,
        };
        world.fill_food(usize::MAX);
        while world.viruses.len() < world.targets.viruses {
            world.spawn_virus();
        }
        world.finish_tick();
        world
    }

    pub fn tick(&self) -> Tick {
        self.tick
    }

    /// Advances the world by one tick.
    pub fn step(&mut self) {
        self.tick = self.tick + 1;
        self.manage_population();
        self.think_bots();
        self.respawn_bots();
        self.rebuild_piece_lists();
        self.apply_actions();
        self.move_everything();
        self.ejected_grid
            .rebuild(&self.ejected, Ejected::live_position);
        self.separate_and_merge_pieces();
        self.refresh_cell_grid();
        self.eat_food();
        self.eat_ejected();
        self.eat_cells();
        self.eat_viruses();
        self.feed_viruses();
        self.decay();
        self.finish_tick();
    }

    /// Spawns the person at once. Fails only when `MAX_PEOPLE` people are in.
    pub fn join_person(&mut self) -> Result<PlayerSlot, WorldFull> {
        if self.people_count() >= MAX_PEOPLE {
            return Err(WorldFull);
        }
        let slot = self.add_player(PlayerKind::Person).ok_or(WorldFull)?;
        self.spawn_player(slot);
        Ok(slot)
    }

    pub fn leave(&mut self, slot: PlayerSlot) {
        self.remove_player(slot);
    }

    pub fn respawn(&mut self, slot: PlayerSlot) -> Result<(), RespawnRefusal> {
        let player = self.player(slot).ok_or(RespawnRefusal::NoSuchPlayer)?;
        if player.is_bot() {
            return Err(RespawnRefusal::NotAPerson);
        }
        if player.life.is_alive() {
            return Err(RespawnRefusal::StillAlive);
        }
        self.spawn_player(slot);
        Ok(())
    }

    /// The point the player's pieces swim to; the latest one wins.
    pub fn set_target(&mut self, slot: PlayerSlot, target: WorldPoint) {
        if let Some(player) = self.player_mut(slot) {
            player.steering = Steering::Toward(target);
        }
    }

    /// Nobody steers the player's pieces until the next target (a person who lost the
    /// connection): they stop where they are instead of swimming on or gathering.
    pub fn stop_steering(&mut self, slot: PlayerSlot) {
        if let Some(player) = self.player_mut(slot) {
            player.steering = Steering::Idle;
        }
    }

    /// Splits every piece big enough on the next tick.
    pub fn press_split(&mut self, slot: PlayerSlot) {
        if let Some(player) = self.player_mut(slot) {
            player.split_pressed = true;
        }
    }

    /// Ejects a blob from every piece big enough on the next tick (at most every few ticks).
    pub fn press_eject(&mut self, slot: PlayerSlot) {
        if let Some(player) = self.player_mut(slot) {
            player.eject_pressed = true;
        }
    }

    pub fn events(&self) -> &[WorldEvent] {
        &self.events
    }

    pub fn clear_events(&mut self) {
        self.events.clear();
    }

    pub fn people_count(&self) -> usize {
        self.players
            .iter()
            .flatten()
            .filter(|player| !player.is_bot())
            .count()
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    pub fn player_count(&self) -> usize {
        self.players.iter().flatten().count()
    }

    pub fn player_info(&self, slot: PlayerSlot) -> Option<PlayerInfo> {
        self.player(slot).map(|player| PlayerInfo {
            kind: match player.kind {
                PlayerKind::Person => PlayerKindInfo::Person,
                PlayerKind::Bot(mind) => PlayerKindInfo::Bot { name: mind.name },
            },
            hue: player.hue,
            life: player.life,
        })
    }

    /// Every occupied slot, in slot order.
    pub fn players(&self) -> impl Iterator<Item = PlayerSlot> + '_ {
        self.players
            .iter()
            .enumerate()
            .filter(|(_, player)| player.is_some())
            .filter_map(|(index, _)| PlayerSlot::new(index))
    }

    pub(crate) fn player(&self, slot: PlayerSlot) -> Option<&Player> {
        self.players.get(slot.index()).and_then(Option::as_ref)
    }

    pub(crate) fn player_mut(&mut self, slot: PlayerSlot) -> Option<&mut Player> {
        self.players.get_mut(slot.index()).and_then(Option::as_mut)
    }

    pub(crate) fn add_player(&mut self, kind: PlayerKind) -> Option<PlayerSlot> {
        let index = self.players.iter().position(Option::is_none)?;
        let slot = PlayerSlot::new(index)?;
        let hue = Hue::new(self.rng.below(u32::from(Hue::FULL_TURN)) as u16);
        let player = Player::new(kind, hue, self.tick);
        if let Some(entry) = self.players.get_mut(index) {
            *entry = Some(player);
        }
        self.events.push(WorldEvent::PlayerJoined { slot });
        Some(slot)
    }

    pub(crate) fn remove_player(&mut self, slot: PlayerSlot) {
        let Some(entry) = self.players.get_mut(slot.index()) else {
            return;
        };
        if entry.take().is_none() {
            return;
        }
        for cell in &mut self.cells {
            if cell.owner == slot {
                cell.fate = CellFate::OwnerLeft;
            }
        }
        // Players leave between ticks or at the start of one, when nothing holds cell indices:
        // their cells go at once, so joins and leaves between two ticks never pile up in storage.
        self.cells.retain(Cell::is_alive);
        self.rebuild_piece_lists();
        self.refresh_cell_grid();
        self.events.push(WorldEvent::PlayerLeft { slot });
    }

    pub(crate) fn next_cell_id(&mut self) -> CellId {
        let id = CellId(self.next_cell_id);
        self.next_cell_id = self.next_cell_id.wrapping_add(1);
        id
    }

    /// Adds a cell and records it among its owner's pieces. Callers keep to the piece limit, so
    /// the storage (`CELL_CAPACITY`) always has room; the guard only keeps it from growing.
    pub(crate) fn push_cell(
        &mut self,
        owner: PlayerSlot,
        position: WorldPoint,
        boost: WorldPoint,
        mass: Mass,
        merge_at: Tick,
    ) {
        if self.cells.len() >= CELL_CAPACITY {
            return;
        }
        let id = self.next_cell_id();
        self.cells.push(Cell {
            id,
            owner,
            position: position.clamped_into_map(mass.radius()),
            boost,
            mass: mass.capped(),
            merge_at,
            fate: CellFate::Alive,
        });
        let index = self.cells.len() - 1;
        let cells = &self.cells;
        if let Some(list) = self.pieces.get_mut(owner.index()) {
            // Pieces eaten or merged this tick still hold entries; drop them to make room, or a
            // full list would silently lose the new piece (and the next one would go past 16).
            if list.is_full() {
                list.retain(|entry| cells.get(entry).is_some_and(Cell::is_alive));
            }
            list.push(index);
        }
    }

    pub(crate) fn rebuild_piece_lists(&mut self) {
        self.pieces.fill(PieceList::EMPTY);
        for (index, cell) in self.cells.iter().enumerate() {
            if cell.is_alive()
                && let Some(list) = self.pieces.get_mut(cell.owner.index())
            {
                list.push(index);
            }
        }
    }

    pub(crate) fn live_piece_count(&self, slot: PlayerSlot) -> usize {
        self.pieces.get(slot.index()).map_or(0, |list| {
            list.iter()
                .filter(|&index| self.cells.get(index).is_some_and(Cell::is_alive))
                .count()
        })
    }

    pub(crate) fn total_mass_of(&self, slot: PlayerSlot) -> Mass {
        let mut total = Mass::ZERO;
        if let Some(list) = self.pieces.get(slot.index()) {
            for index in list.iter() {
                if let Some(cell) = self.cells.get(index)
                    && cell.is_alive()
                {
                    total += cell.mass;
                }
            }
        }
        total
    }

    pub(crate) fn protected_players(&self) -> [bool; MAX_PLAYERS] {
        let mut protected = [false; MAX_PLAYERS];
        for (flag, player) in protected.iter_mut().zip(&self.players) {
            *flag = player.is_some_and(|player| player.life.is_protected(self.tick));
        }
        protected
    }

    /// A uniformly random point at least `margin` from the walls.
    pub(crate) fn random_point(&mut self, margin: f32) -> WorldPoint {
        use crate::tuning::MAP_SIDE;
        let span = MAP_SIDE - 2.0 * margin;
        let x = margin + self.random_unit() * span;
        let y = margin + self.random_unit() * span;
        WorldPoint::new(x, y)
    }

    /// In [0, 1).
    pub(crate) fn random_unit(&mut self) -> f32 {
        (self.rng.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    pub(crate) fn random_angle(&mut self) -> f32 {
        self.random_unit() * std::f32::consts::TAU
    }

    /// Ends a tick: drops what was eaten, notices deaths, refills food and viruses, rebuilds the
    /// grids and the players' views.
    pub(crate) fn finish_tick(&mut self) {
        // A player dies in the tick their last piece is eaten, so this tick's eaters name the
        // killers.
        let mut eaters: [Option<PlayerSlot>; MAX_PLAYERS] = [None; MAX_PLAYERS];
        for cell in &self.cells {
            if let CellFate::EatenBy(eater) = cell.fate
                && let Some(entry) = eaters.get_mut(cell.owner.index())
            {
                *entry = Some(eater);
            }
        }
        self.cells.retain(Cell::is_alive);
        self.food.retain(|food| !food.removed);
        self.ejected.retain(|ejected| !ejected.removed);
        self.viruses.retain(|virus| !virus.removed);
        self.rebuild_piece_lists();
        for index in 0..MAX_PLAYERS {
            let Some(slot) = PlayerSlot::new(index) else {
                continue;
            };
            let has_pieces = self.pieces.get(index).is_some_and(|list| list.len() > 0);
            let Some(Some(player)) = self.players.get_mut(index) else {
                continue;
            };
            if player.life.is_alive() && !has_pieces {
                player.life = Life::Dead { since: self.tick };
                if let Some(Some(eater)) = eaters.get(index) {
                    self.events.push(WorldEvent::Eaten {
                        victim: slot,
                        eater: *eater,
                    });
                }
            }
        }
        self.fill_food(crate::tuning::FOOD_SPAWN_PER_TICK);
        self.top_up_viruses();
        self.refresh_cell_grid();
        self.food_grid.rebuild(&self.food, Food::live_position);
        self.ejected_grid
            .rebuild(&self.ejected, Ejected::live_position);
        self.update_views();
    }

    pub(crate) fn refresh_cell_grid(&mut self) {
        self.cell_grid.rebuild(&self.cells, Cell::live_position);
        self.largest_radius = self
            .cells
            .iter()
            .filter(|cell| cell.is_alive())
            .map(Cell::radius)
            .fold(0.0, f32::max);
    }

    pub(crate) fn bots_wanted(&self) -> usize {
        self.targets
            .population
            .min(TARGET_POPULATION)
            .saturating_sub(self.people_count())
    }
}
