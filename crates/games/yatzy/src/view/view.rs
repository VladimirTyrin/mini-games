use mg_core::Slot;

use crate::model::{Category, Points};
use crate::rules::EndReason;
use crate::settings::DiceMode;
use crate::view::{CategoryPoints, Entry, SheetView, TableDice};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub dice_mode: DiceMode,
    /// By slot.
    pub sheets: Vec<SheetView>,
    /// `None` once the game is over.
    pub current: Option<Slot>,
    pub table: Option<TableDice>,
    /// Throws the current player may still make this turn; 0 with real dice.
    pub throws_left: u8,
    /// Throws made in the match so far: a new number is a new throw to animate.
    pub throw_count: u32,
    /// What the dice on the table give in each category still free to the current player, in the
    /// order of [`Category::ALL`]; all `None` without dice.
    pub offers: [Option<Points>; Category::COUNT],
    /// The points each category can hold; empty unless points are written by hand.
    pub possible_points: Vec<CategoryPoints>,
    pub last_entry: Option<Entry>,
    /// Who may take back [`Self::last_entry`] now.
    pub undo_by: Option<Slot>,
    pub winners: Vec<Slot>,
    pub end: Option<EndReason>,
}
