//! A supported game in the window: its folders and what was found in them.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use eframe::icon_data::from_png_bytes;
use snow_fix_installer::game::Game;
use snow_fix_installer::payload::Payload;
use snow_fix_installer::services::game_locator;
use snow_fix_installer::services::game_version::{self, GameVersion};
use snow_fix_installer::services::installer::{self, PACKAGE_NAME};

use super::preview;

/// Everything the window knows about one of the games.
pub struct GameSetup {
    pub payload: Arc<Payload>,
    pub banner: TextureHandle,
    pub installed: Option<InstalledGame>,
    /// The last folder the player picked did not contain this game.
    pub invalid_choice: bool,
    /// The folder the mod is written to.
    pub output: Option<PathBuf>,
}

impl GameSetup {
    pub fn new(context: &Context, payload: Arc<Payload>) -> Self {
        let game = payload.game;
        Self {
            banner: load_banner(context, game),
            installed: game_locator::find_game(game)
                .map(|folder| InstalledGame::inspect(folder, &payload)),
            invalid_choice: false,
            output: preview::mod_folder(game).or_else(|| game_locator::mod_folder(game)),
            payload,
        }
    }

    pub fn game(&self) -> Game {
        self.payload.game
    }

    pub fn choose_folder(&mut self, folder: PathBuf) {
        self.invalid_choice = !self.game().is_in(&folder);
        if !self.invalid_choice {
            self.installed = Some(InstalledGame::inspect(folder, &self.payload));
        }
    }

    pub fn has_snow_fix(&self) -> bool {
        self.output
            .as_ref()
            .is_some_and(|folder| folder.join(PACKAGE_NAME).is_file())
    }

    pub fn is_ready(&self) -> bool {
        self.output.is_some() && self.installed.as_ref().is_some_and(|game| game.supported)
    }
}

pub struct InstalledGame {
    pub folder: PathBuf,
    /// `None` when the version could not be read.
    pub version: Option<GameVersion>,
    pub supported: bool,
    /// Archive names with whether each one is installed.
    pub maps: Vec<(String, bool)>,
}

impl InstalledGame {
    fn inspect(folder: PathBuf, payload: &Payload) -> Self {
        let version = game_version::read(payload.game, &folder).ok();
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

fn load_banner(context: &Context, game: Game) -> TextureHandle {
    let png: &[u8] = match game {
        Game::Ets2 => include_bytes!("../../assets/banner-ets2.png"),
        Game::Ats => include_bytes!("../../assets/banner-ats.png"),
    };
    let banner = from_png_bytes(png).expect("embedded banner is valid");
    let size = [banner.width as usize, banner.height as usize];
    context.load_texture(
        format!("banner-{}", game.id()),
        ColorImage::from_rgba_unmultiplied(size, &banner.rgba),
        TextureOptions::LINEAR,
    )
}
