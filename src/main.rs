#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod settings;
mod ui;

use std::sync::Arc;

use eframe::egui::ViewportBuilder;
use eframe::icon_data::from_png_bytes;
use snow_fix_installer::payload::Payload;

const PATCHES: &[u8] = include_bytes!("../payload/patches.bin");
const ASSETS: &[u8] = include_bytes!("../payload/assets.bin");
const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let payload = Payload::decode(PATCHES, ASSETS).expect("embedded payload is valid");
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
        Box::new(|context| {
            Ok(Box::new(ui::InstallerApp::new(
                &context.egui_ctx,
                Arc::new(payload),
            )))
        }),
    )
}
