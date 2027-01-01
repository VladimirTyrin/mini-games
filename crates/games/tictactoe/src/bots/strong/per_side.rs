use crate::bots::side::Side;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PerSide<T> {
    bot: T,
    opponent: T,
}

impl<T> PerSide<T> {
    pub(crate) fn new(bot: T, opponent: T) -> Self {
        Self { bot, opponent }
    }

    pub(crate) fn of(&self, side: Side) -> &T {
        match side {
            Side::Bot => &self.bot,
            Side::Opponent => &self.opponent,
        }
    }

    pub(crate) fn of_mut(&mut self, side: Side) -> &mut T {
        match side {
            Side::Bot => &mut self.bot,
            Side::Opponent => &mut self.opponent,
        }
    }
}
