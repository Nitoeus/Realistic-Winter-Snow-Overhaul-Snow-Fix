//! Builds the mod package without the user interface, to check a new payload.
//!
//! Usage: cargo run --release --example build_package <game folder> <output folder>

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use snow_fix_installer::payload::Payload;
use snow_fix_installer::services::installer;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [game, output] = arguments.as_slice() else {
        return Err("usage: build_package <game folder> <output folder>".into());
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("payload");
    let payload = Payload::decode(
        &fs::read(folder.join("patches.bin"))?,
        &fs::read(folder.join("assets.bin"))?,
    )?;

    let started = Instant::now();
    let report = installer::install(&payload, game, output, &AtomicBool::new(false), |_| {})?;
    println!(
        "{} patched, {} skipped, {:.1} s: {}",
        report.patched_files,
        report.skipped_files,
        started.elapsed().as_secs_f32(),
        report.package.display()
    );
    Ok(())
}
