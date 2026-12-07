use crate::bots::BotMind;

#[derive(Clone, Copy, Debug)]
pub(crate) enum PlayerKind {
    Person,
    Bot(BotMind),
}
