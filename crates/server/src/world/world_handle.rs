use tokio::sync::mpsc;

use super::world_command::WorldCommand;

/// Unbounded like the hub's: producers are rate-limited connections and the hub.
#[derive(Clone, Debug)]
pub(crate) struct WorldHandle {
    sender: mpsc::UnboundedSender<WorldCommand>,
}

impl WorldHandle {
    pub(crate) fn new(sender: mpsc::UnboundedSender<WorldCommand>) -> Self {
        Self { sender }
    }

    pub(crate) fn send(&self, command: WorldCommand) {
        if self.sender.send(command).is_err() {
            tracing::debug!("world is gone (shutting down)");
        }
    }
}
