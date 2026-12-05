use crate::model::{Mass, PlayerSlot, Tick, WorldPoint};
use crate::tuning::{
    FOOD_RADIUS, SPAWN_CANDIDATES, SPAWN_PROTECTION_TICKS, START_MASS, VIRUS_SPAWN_INTERVAL_TICKS,
};
use crate::world::{Cell, Food, Life, World};

impl World {
    /// Gives a dead (or new) player one fresh cell away from bigger cells, under protection.
    pub(crate) fn spawn_player(&mut self, slot: PlayerSlot) {
        let mass = Mass::new(START_MASS);
        let radius = mass.radius();
        let position = self.clear_point(radius, |cell| cell.mass.outweighs(mass));
        let now = self.tick;
        let Some(player) = self.player_mut(slot) else {
            return;
        };
        player.life = Life::Alive {
            protected_until: now + SPAWN_PROTECTION_TICKS,
        };
        player.last_eater = None;
        player.target = position;
        self.push_cell(slot, position, WorldPoint::ZERO, mass, Tick(0));
        self.refresh_view(slot);
    }

    /// The best of a few random points: the farthest from the edges of cells that `dangerous`
    /// picks and of viruses.
    pub(crate) fn clear_point(
        &mut self,
        margin: f32,
        dangerous: impl Fn(&Cell) -> bool,
    ) -> WorldPoint {
        let mut best = self.random_point(margin);
        let mut best_clearance = f32::NEG_INFINITY;
        for _ in 0..SPAWN_CANDIDATES {
            let candidate = self.random_point(margin);
            let mut clearance = f32::INFINITY;
            for cell in &self.cells {
                if !cell.removed && dangerous(cell) {
                    clearance = clearance.min(candidate.distance(cell.position) - cell.radius());
                }
            }
            for virus in &self.viruses {
                clearance = clearance.min(candidate.distance(virus.position) - virus.radius());
            }
            if clearance > best_clearance {
                best_clearance = clearance;
                best = candidate;
            }
        }
        best
    }

    /// Adds up to `at_most` pellets towards the food target.
    pub(crate) fn fill_food(&mut self, at_most: usize) {
        let mut added = 0;
        while self.food.len() < self.targets.food && added < at_most {
            let position = self.random_point(FOOD_RADIUS);
            self.food.push(Food {
                position,
                removed: false,
            });
            added += 1;
        }
    }

    pub(crate) fn top_up_viruses(&mut self) {
        if self.viruses.len() < self.targets.viruses
            && self.tick.0.is_multiple_of(VIRUS_SPAWN_INTERVAL_TICKS)
        {
            self.spawn_virus();
        }
    }
}
