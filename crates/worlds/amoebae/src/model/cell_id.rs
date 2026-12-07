/// Stable while the cell lives, so clients can interpolate it between snapshots. Wraps after
/// 2³² cells, long after any cell with an old id is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellId(pub u32);
