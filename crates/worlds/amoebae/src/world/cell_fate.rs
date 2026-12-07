use crate::model::PlayerSlot;

/// What became of a cell during the current tick. Anything but `Alive` is dropped when the tick
/// ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellFate {
    Alive,
    /// Absorbed by a sibling piece.
    Merged,
    EatenBy(PlayerSlot),
    /// Its player left the world.
    OwnerLeft,
}
