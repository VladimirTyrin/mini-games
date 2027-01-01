use mg_snake::{NUMBERS, SIGHT_BYTES, Sight, Turn};

static DARKNESS: [u8; SIGHT_BYTES] = [0; SIGHT_BYTES];

/// What the trainer hears of one snake.
#[derive(Debug, Default)]
pub(crate) struct Chair {
    /// Of a living snake that the trainer plays for.
    pub(crate) sight: Option<Sight>,
    pub(crate) advice: Option<Turn>,
    pub(crate) reward: f32,
    pub(crate) is_over: bool,
    pub(crate) has_won: bool,
}

impl Chair {
    pub(crate) fn advice_code(&self) -> u8 {
        match self.advice {
            Some(Turn::Left) => 0,
            Some(Turn::Straight) => 1,
            Some(Turn::Right) => 2,
            None => 3,
        }
    }

    pub(crate) fn numbers(&self) -> [f32; NUMBERS] {
        self.sight.as_ref().map_or([0.0; NUMBERS], |sight| {
            sight
                .numbers
                .map(|number| number as f32 / Sight::ONE as f32)
        })
    }

    pub(crate) fn cells(&self) -> &[u8] {
        self.sight
            .as_ref()
            .map_or(DARKNESS.as_slice(), |sight| sight.cells.as_slice())
    }
}
