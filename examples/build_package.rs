//! Builds the mod package without the user interface, to check a new payload.
//!
//! Usage: cargo run --release --example build_package <game folder> <output folder>

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use snow_fix_installer::game::Game;
use snow_fix_installer::payload::{Payload, decode_shared};
use snow_fix_installer::services::installer;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [folder, output] = arguments.as_slice() else {
        return Err("usage: build_package <game folder> <output folder>".into());
    };
    let game = Game::detect(folder).ok_or("no supported game in that folder")?;
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("payload");
    let payload = Payload::decode(
        game,
        &fs::read(data.join(game.id()).join("patches.bin"))?,
        &fs::read(data.join(game.id()).join("assets.bin"))?,
        decode_shared(&fs::read(data.join("shared.bin"))?)?,
    )?;

    let started = Instant::now();
    let report = installer::install(&payload, folder, output, &AtomicBool::new(false), |_| {})?;
    println!(
        "{} patched, {} skipped, {:.1} s: {}",
        report.patched_files,
        report.skipped_files,
        started.elapsed().as_secs_f32(),
        report.package.display()
    );
    Ok(())
}
