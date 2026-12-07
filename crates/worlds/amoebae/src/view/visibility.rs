use crate::model::{Mass, PlayerSlot, WorldPoint};
use crate::tuning::{
    EJECTED_MASS, FOOD_RADIUS, MAX_PLAYERS, VIEW_BASE, VIEW_MARGIN, VIEW_PER_SQRT_MASS,
};
use crate::view::{CellView, EjectedView, FoodView, PlayerStatus, Standing, ViewArea, VirusView};
use crate::world::World;

impl World {
    /// Where the player's camera is and how much it shows; after death, where they died.
    pub fn status_of(&self, slot: PlayerSlot) -> Option<PlayerStatus> {
        let player = self.player(slot)?;
        Some(PlayerStatus {
            life: player.life,
            protected: player.life.is_protected(self.tick),
            mass: self.total_mass_of(slot),
            view: player.view,
        })
    }

    pub fn for_each_cell_in(&self, area: ViewArea, mut visit: impl FnMut(CellView)) {
        let reach = area.half_side + self.largest_radius;
        self.cell_grid.for_each_near(area.center, reach, |index| {
            let Some(cell) = self.cells.get(index) else {
                return;
            };
            let radius = cell.radius();
            if cell.is_alive() && area.touches(cell.position, radius) {
                visit(CellView {
                    id: cell.id,
                    owner: cell.owner,
                    position: cell.position,
                    radius,
                    mass: cell.mass,
                });
            }
        });
    }

    pub fn for_each_food_in(&self, area: ViewArea, mut visit: impl FnMut(FoodView)) {
        self.food_grid
            .for_each_near(area.center, area.half_side + FOOD_RADIUS, |index| {
                if let Some(food) = self.food.get(index)
                    && !food.removed
                    && area.touches(food.position, FOOD_RADIUS)
                {
                    visit(FoodView {
                        position: food.position,
                    });
                }
            });
    }

    pub fn for_each_ejected_in(&self, area: ViewArea, mut visit: impl FnMut(EjectedView)) {
        let radius = Mass::new(EJECTED_MASS).radius();
        self.ejected_grid
            .for_each_near(area.center, area.half_side + radius, |index| {
                if let Some(blob) = self.ejected.get(index)
                    && !blob.removed
                    && area.touches(blob.position, radius)
                {
                    visit(EjectedView {
                        position: blob.position,
                    });
                }
            });
    }

    pub fn for_each_virus_in(&self, area: ViewArea, mut visit: impl FnMut(VirusView)) {
        for virus in &self.viruses {
            let radius = virus.radius();
            if !virus.removed && area.touches(virus.position, radius) {
                visit(VirusView {
                    position: virus.position,
                    radius,
                });
            }
        }
    }

    /// Every player by total mass, heaviest first (the dead weigh nothing). Reuses `out`.
    pub fn standings(&self, out: &mut Vec<Standing>) {
        out.clear();
        let mut totals = [0.0f32; MAX_PLAYERS];
        for cell in &self.cells {
            if cell.is_alive()
                && let Some(total) = totals.get_mut(cell.owner.index())
            {
                *total += cell.mass.get();
            }
        }
        for slot in self.players() {
            let mass = totals.get(slot.index()).copied().unwrap_or(0.0);
            out.push(Standing {
                slot,
                mass: Mass::new(mass),
            });
        }
        out.sort_unstable_by(|a, b| {
            b.mass
                .get()
                .total_cmp(&a.mass.get())
                .then(a.slot.cmp(&b.slot))
        });
    }

    pub(crate) fn update_views(&mut self) {
        for index in 0..MAX_PLAYERS {
            if let Some(slot) = PlayerSlot::new(index) {
                self.refresh_view(slot);
            }
        }
    }

    /// The camera follows the mass-weighted centre of the pieces and widens with their mass and
    /// spread. A player with no pieces keeps the last view.
    pub(crate) fn refresh_view(&mut self, slot: PlayerSlot) {
        let Some(list) = self.pieces.get(slot.index()) else {
            return;
        };
        let mut total = 0.0f32;
        let mut weighted = WorldPoint::ZERO;
        for index in list.iter() {
            if let Some(cell) = self.cells.get(index)
                && cell.is_alive()
            {
                total += cell.mass.get();
                weighted += cell.position * cell.mass.get();
            }
        }
        if total <= 0.0 {
            return;
        }
        let center = weighted * (1.0 / total);
        let mut spread = 0.0f32;
        for index in list.iter() {
            if let Some(cell) = self.cells.get(index)
                && cell.is_alive()
            {
                spread = spread.max(cell.position.distance(center) + cell.radius());
            }
        }
        let half_side = (VIEW_BASE + VIEW_PER_SQRT_MASS * total.sqrt()).max(spread + VIEW_MARGIN);
        if let Some(player) = self.player_mut(slot) {
            player.view = ViewArea { center, half_side };
        }
    }
}
