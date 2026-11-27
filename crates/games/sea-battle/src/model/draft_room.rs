/// Whether the ships of a fleet not yet started still fit on the sea ([`crate::FleetDraft::room`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftRoom {
    Fits,
    Full,
}
