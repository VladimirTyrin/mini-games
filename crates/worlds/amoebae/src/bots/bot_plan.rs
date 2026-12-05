#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BotPlan {
    Staying,
    /// Making room for a person: does not respawn and goes once small or eaten.
    Leaving,
}
