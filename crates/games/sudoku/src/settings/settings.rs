use mg_core::{GameSettings, SettingRange, SettingsError};

use crate::settings::{Checking, Level, RawSettings};

/// Valid by construction (see [`GameSettings::parse`]); both fields are closed enums already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub level: Level,
    pub checking: Checking,
}

impl GameSettings for Settings {
    type Raw = RawSettings;

    fn parse(raw: RawSettings) -> Result<Self, SettingsError> {
        Ok(Self {
            level: raw.level,
            checking: raw.checking,
        })
    }

    fn to_raw(&self) -> RawSettings {
        RawSettings {
            level: self.level,
            checking: self.checking,
        }
    }

    fn ranges(_raw: &RawSettings) -> Vec<SettingRange> {
        Vec::new()
    }
}
