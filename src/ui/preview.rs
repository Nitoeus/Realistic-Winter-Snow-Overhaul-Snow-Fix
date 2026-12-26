//! Sample values for the pictures of the documentation; only in debug builds.
//!
//! `SNOW_FIX_PREVIEW` turns them on: `en`, `tr`, or with an update to show, `en 1.2.0`.
//! `SNOW_FIX_PREVIEW_GAME` picks the game that is shown first: `ets2` or `ats`.
//! `SNOW_FIX_PREVIEW_MODS` names an existing mod folder to use instead of the sample.

use std::path::PathBuf;

use snow_fix_installer::game::Game;
use snow_fix_installer::services::update::Version;

use crate::i18n::Language;

fn value() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var("SNOW_FIX_PREVIEW").ok()
}

pub fn newer_version() -> Option<Version> {
    Version::parse(value()?.split_once(' ')?.1)
}

pub fn language() -> Option<Language> {
    let value = value()?;
    Some(if value.starts_with("tr") {
        Language::Tr
    } else {
        Language::En
    })
}

pub fn game() -> Option<Game> {
    value()?;
    let id = std::env::var("SNOW_FIX_PREVIEW_GAME").ok()?;
    Game::ALL.into_iter().find(|game| game.id() == id)
}

/// Keeps the name of this computer's user out of the pictures.
pub fn mod_folder(game: Game) -> Option<PathBuf> {
    value()?;
    let folder = std::env::var_os("SNOW_FIX_PREVIEW_MODS").map(PathBuf::from);
    Some(folder.unwrap_or_else(|| {
        PathBuf::from(r"C:\Users\Player\Documents")
            .join(game.name())
            .join("mod")
    }))
}
