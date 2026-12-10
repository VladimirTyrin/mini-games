/// Digits, rows, columns and boxes.
pub const SIZE: u8 = 9;
pub(crate) const BOX_SIZE: u8 = 3;
pub const CELLS: usize = 81;
/// Moves Undo can take back; older ones are forgotten, which bounds the state.
pub const UNDO_DEPTH: usize = 200;
