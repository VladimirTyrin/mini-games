/// One ship of the fleet while it is placed: its length, and whether a ship that long is on the sea.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipToPlace {
    pub length: u8,
    pub is_placed: bool,
}
