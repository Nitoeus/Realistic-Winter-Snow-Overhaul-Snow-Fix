//! The selected game folder and what was found in it.

use std::path::PathBuf;

use snow_fix_installer::payload::Payload;
use snow_fix_installer::services::game_version::{self, GameVersion};
use snow_fix_installer::services::installer;

pub struct SelectedGame {
    pub folder: PathBuf,
    /// `None` when the version could not be read.
    pub version: Option<GameVersion>,
    pub supported: bool,
    /// Archive names with whether each one is installed.
    pub maps: Vec<(String, bool)>,
}

impl SelectedGame {
    pub fn inspect(folder: PathBuf, payload: &Payload) -> Self {
        let version = game_version::read(&folder).ok();
        let supported =
            version.is_some_and(|version| version.major_minor() == payload.patches.game_version);
        let maps = installer::detect_parts(payload, &folder)
            .into_iter()
            .map(|(archive, installed)| (archive.to_owned(), installed))
            .collect();
        Self {
            folder,
            version,
            supported,
            maps,
        }
    }
}
