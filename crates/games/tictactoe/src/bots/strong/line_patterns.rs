use super::line_weights::{LineWeights, PATTERN_CELLS};
use super::per_side::PerSide;
use crate::bots::side::Side;
use crate::model::LineDirection;
use crate::settings::Dimensions;

const EDGE: u16 = 3;
/// Cells before the one the pattern is centred on.
const REACH: i32 = PATTERN_CELLS as i32 / 2;

/// The patterns of the position under a trained evaluation, kept up to date mark by mark.
#[derive(Debug)]
pub(crate) struct LinePatterns {
    weights: LineWeights,
    /// As the bot sees them (its marks are 1), one per cell and direction.
    patterns: Vec<u16>,
    places: Vec<Vec<PatternPlace>>,
    /// The position's value if that side is to move.
    values: PerSide<i32>,
}

/// Where a cell stands in one of the patterns it belongs to.
#[derive(Clone, Copy, Debug)]
struct PatternPlace {
    pattern: u16,
    shift: u8,
}

impl LinePatterns {
    pub(crate) fn new(dimensions: Dimensions, weights: LineWeights) -> Self {
        let mut patterns = Vec::new();
        let mut places = vec![Vec::new(); dimensions.cell_count()];
        for centre in dimensions.points() {
            for direction in LineDirection::ALL {
                let mut pattern = 0;
                for (shift, steps) in (0_u8..).step_by(2).zip(-REACH..=REACH) {
                    let cell = direction
                        .walk(centre, steps)
                        .and_then(|point| dimensions.index_of(point));
                    match cell.and_then(|cell| places.get_mut(cell)) {
                        None => pattern |= EDGE << shift,
                        Some(places) => places.push(PatternPlace {
                            pattern: patterns.len() as u16,
                            shift,
                        }),
                    }
                }
                patterns.push(pattern);
            }
        }
        let value = |seen: fn(u16) -> u16| {
            patterns
                .iter()
                .map(|&pattern| weights.of(seen(pattern)))
                .sum()
        };
        Self {
            values: PerSide::new(value(|pattern| pattern), value(seen_by_opponent)),
            weights,
            patterns,
            places,
        }
    }

    /// `side` marks the empty `cell`, or takes its mark back from it. Returns the patterns
    /// changed.
    pub(crate) fn toggle(&mut self, cell: u16, side: Side) -> usize {
        let mark = match side {
            Side::Bot => 1,
            Side::Opponent => 2,
        };
        let places = self
            .places
            .get(usize::from(cell))
            .map(Vec::as_slice)
            .unwrap_or_default();
        for place in places {
            let Some(pattern) = self.patterns.get_mut(usize::from(place.pattern)) else {
                continue;
            };
            let old = *pattern;
            let new = old ^ (mark << place.shift);
            *pattern = new;
            *self.values.of_mut(Side::Bot) += self.weights.of(new) - self.weights.of(old);
            *self.values.of_mut(Side::Opponent) +=
                self.weights.of(seen_by_opponent(new)) - self.weights.of(seen_by_opponent(old));
        }
        places.len()
    }

    /// Value of the position for `side`, which is to move.
    pub(crate) fn value(&self, side: Side) -> i32 {
        *self.values.of(side)
    }
}

/// Swaps 1 and 2 in every cell; 0 and 3 stay.
fn seen_by_opponent(pattern: u16) -> u16 {
    const LOW_BITS: u16 = 0x1555;
    ((pattern & LOW_BITS) << 1) | ((pattern >> 1) & LOW_BITS)
}
