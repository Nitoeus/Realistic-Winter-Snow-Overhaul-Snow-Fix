//! Builds the Snow Fix package from the player's game files.

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use flate2::Compression;
use rayon::prelude::*;
use thiserror::Error;

use super::game_version;
use crate::hashfs::{Archive, HashFsError};
use crate::package::{PackageWriter, PackedFile};
use crate::patch::{FilePatch, PatchPart};
use crate::payload::Payload;

pub const PACKAGE_NAME: &str = "Realistic Winter & Snow Overhaul Snow Fix.scs";
const TEMPORARY_EXTENSION: &str = "scs.part";
/// Files patched at once; bounds memory use while keeping every core busy.
const BATCH_SIZE: usize = 48;
const COMPRESSION_LEVEL: u32 = 3;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("the game version is {found}, but {expected} is required")]
    WrongGameVersion { found: String, expected: String },
    #[error("the game version could not be read: {0}")]
    UnknownGameVersion(io::Error),
    #[error("the game files do not match the supported version")]
    NothingToPatch,
    #[error("{archive}: {source}")]
    GameFile {
        archive: String,
        source: HashFsError,
    },
    #[error("the package could not be written: {0}")]
    Output(#[from] io::Error),
    #[error("the installation was cancelled")]
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub package: PathBuf,
    pub patched_files: usize,
    /// Map files left out because the game's copy has changed.
    pub skipped_files: usize,
}

/// Archives of the patch set, with whether the player has them installed.
pub fn detect_parts<'a>(payload: &'a Payload, game: &Path) -> Vec<(&'a str, bool)> {
    let parts = payload.patches.parts.iter();
    parts
        .map(|part| (part.archive.as_str(), archive_path(game, part).is_file()))
        .collect()
}

/// Writes the package into `output`; `progress` receives values from 0 to 1.
pub fn install(
    payload: &Payload,
    game: &Path,
    output: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(f32),
) -> Result<InstallReport, InstallError> {
    check_version(payload, game)?;

    fs::create_dir_all(output)?;
    let package = output.join(PACKAGE_NAME);
    let temporary = package.with_extension(TEMPORARY_EXTENSION);
    let result = write_package(payload, game, &temporary, cancel, progress)
        .and_then(|counts| Ok(fs::rename(&temporary, &package).map(|()| counts)?));
    match result {
        Ok((patched_files, skipped_files)) => Ok(InstallReport {
            package,
            patched_files,
            skipped_files,
        }),
        Err(error) => {
            // The half-written file is useless; the original error matters more
            // than a failed cleanup.
            let _ = fs::remove_file(&temporary);
            Err(error)
        }
    }
}

fn check_version(payload: &Payload, game: &Path) -> Result<(), InstallError> {
    let version =
        game_version::read(payload.game, game).map_err(InstallError::UnknownGameVersion)?;
    let expected = &payload.patches.game_version;
    if version.major_minor() != *expected {
        return Err(InstallError::WrongGameVersion {
            found: version.to_string(),
            expected: expected.clone(),
        });
    }
    Ok(())
}

fn write_package(
    payload: &Payload,
    game: &Path,
    target: &Path,
    cancel: &AtomicBool,
    progress: impl Fn(f32),
) -> Result<(usize, usize), InstallError> {
    let parts: Vec<&PatchPart> = payload
        .patches
        .parts
        .iter()
        .filter(|part| archive_path(game, part).is_file())
        .collect();
    let total: usize = parts.iter().map(|part| part.files.len()).sum();

    let mut writer = PackageWriter::new(BufWriter::with_capacity(1 << 20, File::create(target)?));
    for asset in payload.files() {
        writer.add(asset)?;
    }

    let (mut patched, mut skipped) = (0, 0);
    for part in parts {
        let fail = |source| InstallError::GameFile {
            archive: part.archive.clone(),
            source,
        };
        let archive = Archive::open(&archive_path(game, part)).map_err(fail)?;
        for batch in part.files.chunks(BATCH_SIZE) {
            if cancel.load(Ordering::Relaxed) {
                return Err(InstallError::Cancelled);
            }
            let files: Vec<_> = batch
                .par_iter()
                .map(|file| build_file(&archive, part, file))
                .collect();
            for file in files {
                match file? {
                    Some(file) => {
                        writer.add(&file)?;
                        patched += 1;
                    }
                    None => skipped += 1,
                }
            }
            progress((patched + skipped) as f32 / total as f32);
        }
    }
    if patched == 0 {
        return Err(InstallError::NothingToPatch);
    }
    writer.finish()?;
    Ok((patched, skipped))
}

/// Returns `None` when the game's copy is not the one the patch was made for.
fn build_file(
    archive: &Archive,
    part: &PatchPart,
    patch: &FilePatch,
) -> Result<Option<PackedFile>, InstallError> {
    let Some(entry) = archive.find(patch.key) else {
        return Ok(None);
    };
    let original = archive
        .read(entry)
        .map_err(|source| InstallError::GameFile {
            archive: part.archive.clone(),
            source,
        })?;
    let Some(content) = patch.apply(original) else {
        return Ok(None);
    };
    let path = format!("{}/{}", part.mount, patch.path);
    Ok(Some(PackedFile::new(
        path,
        &content,
        Compression::new(COMPRESSION_LEVEL),
    )?))
}

fn archive_path(game: &Path, part: &PatchPart) -> PathBuf {
    game.join(&part.archive).with_extension("scs")
}
