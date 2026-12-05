use crate::model::{Hue, PlayerSlot, Tick, WorldPoint};
use crate::view::ViewArea;
use crate::world::{Life, PlayerKind};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Player {
    pub(crate) kind: PlayerKind,
    pub(crate) hue: Hue,
    pub(crate) target: WorldPoint,
    pub(crate) split_pressed: bool,
    pub(crate) eject_pressed: bool,
    pub(crate) next_eject: Tick,
    pub(crate) life: Life,
    /// Who ate the player's most recent lost piece: the killer once the last one goes.
    pub(crate) last_eater: Option<PlayerSlot>,
    /// Kept after death, so the camera stays where the player died.
    pub(crate) view: ViewArea,
}

impl Player {
    pub(crate) fn new(kind: PlayerKind, hue: Hue, now: Tick) -> Self {
        Self {
            kind,
            hue,
            target: WorldPoint::ZERO,
            split_pressed: false,
            eject_pressed: false,
            next_eject: now,
            life: Life::Dead { since: now },
            last_eater: None,
            view: ViewArea::default(),
        }
    }

    pub(crate) fn is_bot(&self) -> bool {
        matches!(self.kind, PlayerKind::Bot(_))
    }
}
