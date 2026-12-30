use mg_core::{GameSettings, SettingRange, SettingsError};

use crate::settings::{DiceMode, RawSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Settings {
    pub dice_mode: DiceMode,
}

impl GameSettings for Settings {
    type Raw = RawSettings;

    fn parse(raw: RawSettings) -> Result<Self, SettingsError> {
        Ok(Self {
            dice_mode: raw.dice_mode,
        })
    }

    fn to_raw(&self) -> RawSettings {
        RawSettings {
            dice_mode: self.dice_mode,
        }
    }

    fn ranges(_raw: &RawSettings) -> Vec<SettingRange> {
        Vec::new()
    }
}
