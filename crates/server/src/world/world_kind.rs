use mg_protocol::proto;

/// The online worlds this server runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorldKind {
    Amoebae,
}

impl WorldKind {
    /// `None` for an unspecified or unknown world.
    pub(crate) fn parse(wire: i32) -> Option<WorldKind> {
        match proto::WorldKind::try_from(wire).ok()? {
            proto::WorldKind::Amoebae => Some(WorldKind::Amoebae),
            proto::WorldKind::Unspecified => None,
        }
    }
}
