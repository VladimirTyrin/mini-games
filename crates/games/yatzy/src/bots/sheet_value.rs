use super::ExpectedPoints;
use crate::model::{Category, Points, Sheet};
use crate::rules::{UPPER_BONUS, UPPER_BONUS_FROM};

/// How far a bot looks when it chooses a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Foresight {
    /// The points written now.
    ThisTurn,
    /// Also what the lines left (and the bonus) may still bring.
    WholeSheet,
}

/// What a free line still brings on average, in tenths of a point, in the order of
/// [`Category::ALL`]. Fitted (with [`BONUS_TENTHS`]) to the exact solution of the solitaire game,
/// see `docs/yatzy.md`.
const FREE_LINE_TENTHS: [i64; Category::COUNT] = [
    84, 97, 118, 143, 169, 193, 295, 258, 255, 160, 217, 331, 275, 129, 296,
];

/// How far behind the pace for the bonus (three dice of every number) [`BONUS_TENTHS`] starts.
const FURTHEST_BEHIND: i64 = 12;

/// What the bonus is still worth, in tenths of a point, from [`FURTHEST_BEHIND`] points behind
/// the pace to eight ahead of it.
const BONUS_TENTHS: [i64; 21] = [
    0, 5, 8, 11, 16, 21, 33, 46, 61, 78, 96, 112, 167, 191, 217, 235, 254, 270, 285, 297, 328,
];

/// Dice of a number that keep the pace: three of each make exactly the bonus.
const PACE_DICE: u32 = 3;

/// What a sheet is worth once a line is written on it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SheetValue {
    foresight: Foresight,
    /// What all its free lines still bring.
    free_lines_tenths: i64,
    upper_sum: u32,
    /// What the free upper lines give at the pace.
    pace_left: u32,
}

fn line_tenths(category: Category) -> i64 {
    FREE_LINE_TENTHS
        .get(category.index())
        .copied()
        .unwrap_or_default()
}

fn pace_of(category: Category) -> u32 {
    category
        .upper_face()
        .map_or(0, |face| face.pips() * PACE_DICE)
}

impl SheetValue {
    pub(crate) fn new(foresight: Foresight, sheet: &Sheet) -> Self {
        Self {
            foresight,
            free_lines_tenths: sheet.free().map(line_tenths).sum(),
            upper_sum: sheet.upper_sum(),
            pace_left: sheet.free().map(pace_of).sum(),
        }
    }

    /// The points written now, and with foresight what the rest of the sheet may bring.
    pub(crate) fn after(self, category: Category, points: Points) -> ExpectedPoints {
        let written = i64::from(points.get()) * 10;
        ExpectedPoints::from_tenths(match self.foresight {
            Foresight::ThisTurn => written,
            Foresight::WholeSheet => {
                let lines_left = self.free_lines_tenths - line_tenths(category);
                written + lines_left + self.bonus_tenths(category, points)
            }
        })
    }

    /// The bonus: in full once earned, before that by how the sheet keeps up with the pace.
    fn bonus_tenths(self, written: Category, points: Points) -> i64 {
        let written_above = written.upper_face().map_or(0, |_| points.get());
        let sum = self.upper_sum + written_above;
        if sum >= UPPER_BONUS_FROM {
            return i64::from(UPPER_BONUS) * 10;
        }
        let pace_left = self.pace_left.saturating_sub(pace_of(written));
        if pace_left == 0 {
            return 0;
        }
        let ahead = i64::from(sum + pace_left) - i64::from(UPPER_BONUS_FROM);
        let step = usize::try_from(ahead + FURTHEST_BEHIND).unwrap_or(0);
        BONUS_TENTHS
            .get(step.min(BONUS_TENTHS.len() - 1))
            .copied()
            .unwrap_or(0)
    }
}
