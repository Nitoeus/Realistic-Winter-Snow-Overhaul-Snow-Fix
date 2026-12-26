#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod settings;
mod ui;

use std::sync::Arc;

use eframe::egui::ViewportBuilder;
use eframe::icon_data::from_png_bytes;
use snow_fix_installer::game::Game;
use snow_fix_installer::payload::{Payload, decode_shared};

const SHARED: &[u8] = include_bytes!("../payload/shared.bin");
const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let shared = decode_shared(SHARED).expect("embedded payload is valid");
    let payloads = Game::ALL.map(|game| {
        let (patches, assets) = embedded(game);
        let payload = Payload::decode(game, patches, assets, shared.clone());
        Arc::new(payload.expect("embedded payload is valid"))
    });
    let icon = from_png_bytes(ICON).expect("embedded icon is valid");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(ui::theme::WINDOW_SIZE)
            .with_min_inner_size(ui::theme::WINDOW_MIN_SIZE)
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Realistic Winter & Snow Overhaul Snow Fix",
        options,
        Box::new(|context| Ok(Box::new(ui::InstallerApp::new(&context.egui_ctx, payloads)))),
    )
}

/// Change list and textures built into the program.
fn embedded(game: Game) -> (&'static [u8], &'static [u8]) {
    match game {
        Game::Ets2 => (
            include_bytes!("../payload/ets2/patches.bin"),
            include_bytes!("../payload/ets2/assets.bin"),
        ),
        Game::Ats => (
            include_bytes!("../payload/ats/patches.bin"),
            include_bytes!("../payload/ats/assets.bin"),
        ),
    }
}
