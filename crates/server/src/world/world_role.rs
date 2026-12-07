use mg_protocol::proto;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorldRole {
    Player,
    Spectator,
}

impl WorldRole {
    /// `None` for an unspecified or unknown role.
    pub(crate) fn parse(wire: i32) -> Option<WorldRole> {
        match proto::WorldRole::try_from(wire).ok()? {
            proto::WorldRole::Player => Some(WorldRole::Player),
            proto::WorldRole::Spectator => Some(WorldRole::Spectator),
            proto::WorldRole::Unspecified => None,
        }
    }

    pub(crate) fn to_wire(self) -> proto::WorldRole {
        match self {
            WorldRole::Player => proto::WorldRole::Player,
            WorldRole::Spectator => proto::WorldRole::Spectator,
        }
    }
}
