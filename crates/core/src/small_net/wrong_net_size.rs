/// These bytes are not the network the bot expects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongNetSize {
    pub found: usize,
}
