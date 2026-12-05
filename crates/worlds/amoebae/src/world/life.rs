use crate::model::Tick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    /// Cannot eat other players or be eaten by them before `protected_until`.
    Alive {
        protected_until: Tick,
    },
    Dead {
        since: Tick,
    },
}

impl Life {
    pub fn is_alive(self) -> bool {
        matches!(self, Life::Alive { .. })
    }

    pub fn is_protected(self, now: Tick) -> bool {
        matches!(self, Life::Alive { protected_until } if now < protected_until)
    }
}
