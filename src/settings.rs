//! Remembers the language the player picked by hand.

use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
    pub language: Option<Language>,
}

impl Settings {
    /// Missing or unreadable settings simply mean "nothing was chosen yet".
    pub fn load() -> Self {
        settings_file()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = settings_file() else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)
    }
}

fn settings_file() -> Option<PathBuf> {
    Some(
        dirs::config_dir()?
            .join("Realistic Winter & Snow Overhaul Snow Fix")
            .join("settings.json"),
    )
}
