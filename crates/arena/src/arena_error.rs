use std::path::PathBuf;

use mg_registry::{ApplyError, CreateError};

#[derive(Debug, thiserror::Error)]
pub enum ArenaError {
    #[error("unknown game `{id}`; known games: {}", known.join(", "))]
    UnknownGame {
        id: String,
        known: Vec<&'static str>,
    },
    #[error("{game} has no bot `{name}`; its bots: {}", known.join(", "))]
    UnknownBot {
        game: &'static str,
        name: String,
        known: Vec<String>,
    },
    #[error("`{0}` is a learned bot: only the arena plays it")]
    ArenaOnlyBot(String),
    #[error("`{0}` has no network to replace")]
    BotWithoutNet(String),
    #[error("settings are not valid protobuf JSON of GameSettings: {0}")]
    SettingsJson(#[source] serde_json::Error),
    #[error("the settings are for {settings}, not for {game}")]
    SettingsForAnotherGame {
        game: &'static str,
        settings: &'static str,
    },
    #[error("cannot set up the match: {0}")]
    Setup(#[from] CreateError),
    #[error("the learned bots know only the 15×15 board with five in a row")]
    LabBoard,
    #[error("no learned bot plays {0}")]
    NoLabBots(&'static str),
    #[error("cannot load a learned bot: {0}")]
    TicTacToeModel(#[from] mg_tictactoe_lab::ModelError),
    #[error("cannot load a learned bot: {0}")]
    SnakeModel(#[from] mg_snake_lab::ModelError),
    #[error("cannot write the report {}: {source}", path.display())]
    WriteReport {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot encode the report: {0}")]
    EncodeReport(#[source] serde_json::Error),
    #[error("a game does not play again from its own frames: {0}")]
    PlayAgain(#[from] ApplyError),
    #[error("cannot write replay {}: {source}", path.display())]
    WriteReplay {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
