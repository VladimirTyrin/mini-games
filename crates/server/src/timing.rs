use std::time::Duration;

/// Server timeouts and grace periods. Production uses [`Timing::default`]; tests shorten them
/// so a scenario like "the budget runs out" finishes in milliseconds instead of a minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    /// A connection that has not signed in within this time is closed.
    pub hello_timeout: Duration,
    /// Clients ping every 15 s; silence for longer than this closes the connection.
    pub idle_timeout: Duration,
    /// How long a disconnected session keeps its lobby seat.
    pub resume_grace: Duration,
    /// Real-time games, per seat and match: how long the match waits for a disconnected human
    /// in total.
    pub disconnect_budget: Duration,
    /// Real-time games: other players may vote to drop a disconnected seat after this long.
    pub drop_vote_after: Duration,
    /// Turn-based games wait for a disconnected human without a limit, and only on their turn;
    /// the others may vote to drop the seat once one such wait has lasted this long.
    pub turn_drop_vote_after: Duration,
    /// A match in which every human seat is disconnected ends without a result after this long.
    pub everyone_away_timeout: Duration,
    pub resume_countdown: Duration,
    /// Lobby list pushes are coalesced over this window.
    pub lobby_list_coalesce: Duration,
    /// Lobbies outside a match close after this long without activity.
    pub idle_lobby_timeout: Duration,
    pub housekeeping_every: Duration,
    /// An unanswered invitation into a lobby closes after this long.
    pub invite_lifetime: Duration,
    /// Games where each seat first sends a private command (Sea Battle's fleet): how long people
    /// have for it before the game chooses one for them.
    pub secret_setup: Duration,
    /// A turn-based bot's move is played no sooner than this after its turn began, however fast
    /// it decided, when the move before was a bot's: bots playing each other, or one bot after
    /// another, would be too fast to follow.
    pub bot_move_min: Duration,
    /// The same right after a person's move: they saw their own move as long as they liked, and
    /// need only a moment for what it brought (a hit, a guessed letter).
    pub bot_answer_min: Duration,
    /// How long a disconnected member of the Amoebae world keeps their place (and cell); a
    /// resume within it takes them back.
    pub world_away_grace: Duration,
    /// World summaries (how many play) go to the hub at most this often.
    pub world_summary_every: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            hello_timeout: Duration::from_secs(10),
            idle_timeout: Duration::from_secs(45),
            resume_grace: Duration::from_secs(60),
            disconnect_budget: Duration::from_secs(60),
            drop_vote_after: Duration::from_secs(20),
            turn_drop_vote_after: Duration::from_secs(3 * 60),
            everyone_away_timeout: Duration::from_secs(60 * 60),
            resume_countdown: Duration::from_secs(3),
            lobby_list_coalesce: Duration::from_millis(250),
            idle_lobby_timeout: Duration::from_secs(60 * 60),
            housekeeping_every: Duration::from_secs(60),
            invite_lifetime: Duration::from_secs(90),
            secret_setup: Duration::from_secs(90),
            bot_move_min: Duration::from_millis(700),
            bot_answer_min: Duration::from_millis(250),
            world_away_grace: Duration::from_secs(10),
            world_summary_every: Duration::from_secs(1),
        }
    }
}
