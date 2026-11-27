/// How soon after its turn began a turn-based bot may play, however fast it decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BotPace {
    /// Right after a person's move: just long enough for them to see what it brought (a hit, a
    /// guessed letter) before the answer lands (`Timing::bot_answer_min`).
    Answer,
    /// After a bot's move, or with no move before: long enough to follow that move
    /// (`Timing::bot_move_min`).
    Followable,
}
