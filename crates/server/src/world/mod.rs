//! The Amoebae world on the server: one actor ticking `mg_amoebae::World` and sending each
//! member a snapshot of what they see. See `docs/amoebae.md`.

mod camera;
mod member;
mod member_role;
mod players;
mod presence;
mod reply_to;
mod snapshot;
mod standings;
mod tick_stats;
mod world_actor;
mod world_command;
mod world_handle;
mod world_kind;
mod world_role;

#[cfg(test)]
mod snapshot_tests;
#[cfg(test)]
mod world_actor_tests;

pub(crate) use reply_to::ReplyTo;
pub(crate) use world_actor::WorldActor;
pub(crate) use world_command::WorldCommand;
pub(crate) use world_handle::WorldHandle;
pub(crate) use world_kind::WorldKind;
pub(crate) use world_role::WorldRole;
