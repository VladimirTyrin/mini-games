//! Mini games server: WebSocket (protobuf JSON) front end, lobbies, lockstep match actors built
//! on the shared game core, and the Amoebae world. See `docs/architecture.md`.

mod app;
mod auth;
mod authenticated;
mod clock;
mod codec;
mod config;
mod connection;
mod connection_limiter;
mod context;
mod error_chain;
mod hex;
mod hub;
mod ids;
mod limits;
mod matches;
mod outbound;
mod outbound_frame;
mod player_id;
mod push;
mod replay_parts;
mod social;
mod text;
mod timing;
mod token_bucket;
mod world;

pub use app::{ServeError, serve};
pub use config::Config;
pub use timing::Timing;
