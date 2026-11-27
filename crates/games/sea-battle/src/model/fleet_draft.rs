use crate::model::{Cell, DraftRoom, FLEET_LENGTHS, Orientation, Ship, ShipToPlace};

/// Placements the room search tries before it gives up and answers [`DraftRoom::Fits`].
const ROOM_SEARCH_BUDGET: u32 = 20_000;

/// A fleet being placed deck by deck: any set of filled cells, not yet a fleet. The rules tell the
/// editor which cells may take the next deck, which ships the cells make and whether the ships not
/// yet started still fit. Hints for the player only: whether the finished fleet is legal is
/// [`crate::Fleet::parse`]'s call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetDraft {
    filled: [bool; Cell::COUNT],
}

impl FleetDraft {
    pub fn new(filled: impl IntoIterator<Item = Cell>) -> Self {
        let mut draft = Self {
            filled: [false; Cell::COUNT],
        };
        for cell in filled {
            mark(&mut draft.filled, cell);
        }
        draft
    }

    fn is_filled(&self, cell: Cell) -> bool {
        is_marked(&self.filled, cell)
    }

    fn filled_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        Cell::all().filter(|cell| self.is_filled(*cell))
    }

    /// Groups of filled cells joined by a side, each in row order.
    fn groups(&self) -> Vec<Vec<Cell>> {
        let mut seen = [false; Cell::COUNT];
        let mut groups = Vec::new();
        for start in self.filled_cells() {
            if is_marked(&seen, start) {
                continue;
            }
            mark(&mut seen, start);
            let mut group = Vec::new();
            let mut queue = vec![start];
            while let Some(cell) = queue.pop() {
                group.push(cell);
                for next in cell.sides() {
                    if self.is_filled(next) && !is_marked(&seen, next) {
                        mark(&mut seen, next);
                        queue.push(next);
                    }
                }
            }
            group.sort_unstable_by_key(|cell| cell.index());
            groups.push(group);
        }
        groups
    }

    /// A group in row order as a ship; `None` for a bent one or one longer than any ship.
    fn as_ship(group: &[Cell]) -> Option<Ship> {
        let (&bow, _) = group.split_first()?;
        let length = u8::try_from(group.len()).ok()?;
        let orientation = if group.iter().all(|cell| cell.y() == bow.y()) {
            Orientation::Horizontal
        } else if group.iter().all(|cell| cell.x() == bow.x()) {
            Orientation::Vertical
        } else {
            return None;
        };
        Ship::new(bow, length, orientation)
    }

    /// The ships the filled cells make, by their first cell in row order.
    pub fn ships(&self) -> Vec<Ship> {
        self.groups()
            .iter()
            .filter_map(|group| Self::as_ship(group))
            .collect()
    }

    /// Whether the filled cells may still grow into a fleet: no more decks than a fleet has, every
    /// group a straight ship of at most four, no two touching at a corner, for every length from
    /// two up no more ships that long or longer than the fleet has, and enough decks left to join
    /// the lone decks the fleet has no ships for. Room on the sea is [`Self::room`]'s question.
    pub fn keeps_to_rules(&self) -> bool {
        let fleet_decks: usize = FLEET_LENGTHS
            .iter()
            .map(|length| usize::from(*length))
            .sum();
        let decks = self.filled_cells().count();
        let Some(decks_left) = fleet_decks.checked_sub(decks) else {
            return false;
        };
        let groups = self.groups();
        let Some(lengths) = groups
            .iter()
            .map(|group| Self::as_ship(group).map(Ship::length))
            .collect::<Option<Vec<u8>>>()
        else {
            return false;
        };
        // Every group is straight, so two filled cells meeting at a corner are two ships.
        let corners_touch = self.filled_cells().any(|cell| {
            [(-1, -1), (1, -1), (-1, 1), (1, 1)]
                .into_iter()
                .filter_map(|(dx, dy)| cell.offset(dx, dy))
                .any(|near| self.is_filled(near))
        });
        if corners_touch {
            return false;
        }
        for length in 2..=Ship::MAX_LENGTH {
            let ships_that_long = lengths.iter().filter(|own| **own >= length).count();
            let fleet_ships_that_long = FLEET_LENGTHS.iter().filter(|own| **own >= length).count();
            if ships_that_long > fleet_ships_that_long {
                return false;
            }
        }
        // Lone decks are not counted above: two of them become one ship once the cell between them
        // is filled. That cell is a deck of its own, and a deck joins at most two groups (a third
        // would bend the ship), so each deck left takes at most one group off the count.
        groups.len() <= FLEET_LENGTHS.len() + decks_left
    }

    /// The free cells where one more deck keeps to the rules ([`Self::keeps_to_rules`]).
    pub fn open_cells(&self) -> Vec<Cell> {
        Cell::all()
            .filter(|cell| !self.is_filled(*cell))
            .filter(|cell| {
                let mut next = self.clone();
                mark(&mut next.filled, *cell);
                next.keeps_to_rules()
            })
            .collect()
    }

    /// The fleet's ships, longest first, each with whether a ship that long is on the sea.
    pub fn ships_to_place(&self) -> Vec<ShipToPlace> {
        let mut placed: Vec<u8> = self.ships().iter().map(|ship| ship.length()).collect();
        FLEET_LENGTHS
            .iter()
            .map(|&length| {
                let at = placed.iter().position(|own| *own == length);
                if let Some(at) = at {
                    placed.swap_remove(at);
                }
                ShipToPlace {
                    length,
                    is_placed: at.is_some(),
                }
            })
            .collect()
    }

    /// Whether the ships not yet started still have room: each group stands for the shortest ship
    /// it can still become, and the others must fit, longest first, on cells that touch nothing
    /// filled. A bounded search: out of tries, it answers [`DraftRoom::Fits`].
    pub fn room(&self) -> DraftRoom {
        let mut not_started: Vec<u8> = FLEET_LENGTHS.iter().rev().copied().collect();
        let mut sizes: Vec<usize> = self.groups().iter().map(Vec::len).collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        for size in sizes {
            if let Some(at) = not_started
                .iter()
                .position(|length| usize::from(*length) >= size)
            {
                not_started.remove(at);
            }
        }
        not_started.reverse();
        let mut blocked = [false; Cell::COUNT];
        for cell in self.filled_cells() {
            block_around(&mut blocked, cell);
        }
        let mut budget = ROOM_SEARCH_BUDGET;
        if fits(&not_started, blocked, &mut budget) {
            DraftRoom::Fits
        } else {
            DraftRoom::Full
        }
    }
}

/// Whether ships of `lengths` fit, in this order, on cells not `blocked`; yes once out of budget.
fn fits(lengths: &[u8], blocked: [bool; Cell::COUNT], budget: &mut u32) -> bool {
    let Some((&length, rest)) = lengths.split_first() else {
        return true;
    };
    let orientations: &[Orientation] = if length == 1 {
        &[Orientation::Horizontal]
    } else {
        &[Orientation::Horizontal, Orientation::Vertical]
    };
    for bow in Cell::all() {
        for &orientation in orientations {
            *budget = budget.saturating_sub(1);
            if *budget == 0 {
                return true;
            }
            let Some(ship) = Ship::new(bow, length, orientation) else {
                continue;
            };
            if ship.cells().any(|cell| is_marked(&blocked, cell)) {
                continue;
            }
            let mut next = blocked;
            for cell in ship.cells() {
                block_around(&mut next, cell);
            }
            if fits(rest, next, budget) {
                return true;
            }
        }
    }
    false
}

fn is_marked(cells: &[bool; Cell::COUNT], cell: Cell) -> bool {
    cells.get(cell.index()).copied().unwrap_or(false)
}

fn mark(cells: &mut [bool; Cell::COUNT], cell: Cell) {
    if let Some(marked) = cells.get_mut(cell.index()) {
        *marked = true;
    }
}

/// Marks `cell` and every cell sharing a side or a corner with it.
fn block_around(cells: &mut [bool; Cell::COUNT], cell: Cell) {
    mark(cells, cell);
    for near in cell.around() {
        mark(cells, near);
    }
}
