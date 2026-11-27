use mg_core::CoreRng;

use crate::model::fleet::{RANDOM_RESTARTS, place_at_random, stands_clear_of};
use crate::model::{Cell, DraftRoom, FLEET_LENGTHS, Fleet, Orientation, Ship, ShipToPlace};

/// Placements the room search tries before it gives up and answers [`DraftRoom::Fits`].
const ROOM_SEARCH_BUDGET: u32 = 20_000;

/// A fleet being placed deck by deck: any set of filled cells, not yet a fleet. The rules tell the
/// editor which cells may take the next deck, which ships the cells make and whether the ships not
/// yet started still fit, and fill in the rest at random. Hints for the player only: whether the
/// finished fleet is legal is [`crate::Fleet::parse`]'s call.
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

    /// Each group, longest first, claims the shortest of the fleet's ships it can still become.
    fn claims(&self) -> Claims {
        let mut not_started: Vec<u8> = FLEET_LENGTHS.iter().rev().copied().collect();
        let mut groups = self.groups();
        groups.sort_by_key(|group| std::cmp::Reverse(group.len()));
        let mut claimed = Vec::with_capacity(groups.len());
        let mut unclaimed_groups = 0;
        for group in groups {
            match not_started
                .iter()
                .position(|length| usize::from(*length) >= group.len())
            {
                Some(at) => claimed.push(Claim {
                    group,
                    length: not_started.remove(at),
                }),
                None => unclaimed_groups += 1,
            }
        }
        not_started.reverse();
        Claims {
            claimed,
            unclaimed_groups,
            not_started,
        }
    }

    /// Whether the ships not yet started still have room: each group stands for the shortest ship
    /// it can still become, and the others must fit, longest first, on cells that touch nothing
    /// filled. A bounded search: out of tries, it answers [`DraftRoom::Fits`].
    pub fn room(&self) -> DraftRoom {
        let mut blocked = [false; Cell::COUNT];
        for cell in self.filled_cells() {
            block_around(&mut blocked, cell);
        }
        let mut budget = ROOM_SEARCH_BUDGET;
        if fits(&self.claims().not_started, blocked, &mut budget) {
            DraftRoom::Fits
        } else {
            DraftRoom::Full
        }
    }

    /// A fleet holding every filled cell, with the rest placed at random: each group grows into
    /// the shortest ship it can still become (lone decks are never joined), the ships not yet
    /// started go where they touch nothing. `None` when the cells break the rules, more groups
    /// than ships are on the sea, or no attempt found room.
    pub fn fill(&self, rng: &mut CoreRng) -> Option<Fleet> {
        if !self.keeps_to_rules() {
            return None;
        }
        let claims = self.claims();
        if claims.unclaimed_groups > 0 {
            return None;
        }
        (0..RANDOM_RESTARTS)
            .find_map(|_| self.try_fill(&claims, rng))
            .and_then(|ships| Fleet::parse(&ships).ok())
    }

    fn try_fill(&self, claims: &Claims, rng: &mut CoreRng) -> Option<Vec<Ship>> {
        let mut ships: Vec<Ship> = Vec::with_capacity(FLEET_LENGTHS.len());
        // The grown groups first: they have the fewest places to go.
        for claim in &claims.claimed {
            let places: Vec<Ship> = ships_covering(&claim.group, claim.length)
                .filter(|ship| self.is_clear_for(*ship, &claim.group, &ships))
                .collect();
            let pick = rng.below(u32::try_from(places.len()).ok()?);
            ships.push(*places.get(usize::try_from(pick).ok()?)?);
        }
        for &length in &claims.not_started {
            let placed = place_at_random(rng, length, |ship| self.is_clear_for(ship, &[], &ships))?;
            ships.push(placed);
        }
        Some(ships)
    }

    /// Whether `ship` touches none of `ships` and no filled cell but those of its own `group`.
    fn is_clear_for(&self, ship: Ship, group: &[Cell], ships: &[Ship]) -> bool {
        stands_clear_of(ship, ships)
            && !self
                .filled_cells()
                .any(|cell| !group.contains(&cell) && ship.touches(cell))
    }
}

/// A group of filled cells and the length of the fleet's ship it is to become.
#[derive(Debug)]
struct Claim {
    group: Vec<Cell>,
    length: u8,
}

/// [`FleetDraft::claims`]: the groups with their ships, how many groups found none, and the
/// fleet's ships no group claimed, longest first.
#[derive(Debug)]
struct Claims {
    claimed: Vec<Claim>,
    unclaimed_groups: usize,
    not_started: Vec<u8>,
}

/// The ships of `length` that cover a straight `group` in row order: along its line, from flush
/// with its first cell back to flush with its last; a lone deck either way.
fn ships_covering(group: &[Cell], length: u8) -> impl Iterator<Item = Ship> + '_ {
    let first = group.first().copied();
    let horizontal = group
        .iter()
        .all(|cell| Some(cell.y()) == first.map(Cell::y));
    // A lone deck of a one-decker is one ship, whichever way it is said to face.
    let vertical = group
        .iter()
        .all(|cell| Some(cell.x()) == first.map(Cell::x))
        && !(horizontal && length == 1);
    let spare = usize::from(length).saturating_sub(group.len());
    [
        (Orientation::Horizontal, horizontal),
        (Orientation::Vertical, vertical),
    ]
    .into_iter()
    .filter(|(_, is_along)| *is_along)
    .flat_map(move |(orientation, _)| {
        (0..=spare).filter_map(move |back| {
            let bow = orientation.advance(first?, -i8::try_from(back).ok()?)?;
            Ship::new(bow, length, orientation)
        })
    })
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
