/// Which make of a bot played: kept with a match, so a replay tells an older one from today's.
/// Counted from 1 for each bot on its own, one more whenever it starts to play differently (a
/// new network, another search).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BotVersion(u16);

impl BotVersion {
    pub const fn new(number: u16) -> Self {
        Self(number)
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}
