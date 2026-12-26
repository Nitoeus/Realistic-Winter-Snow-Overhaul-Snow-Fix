//! Developer tool: compares the hand-made Snow Fix folders with the original
//! game archives and writes the payload that gets embedded into the installer.
//!
//! Usage: build_payload <ETS2 folder> <ETS2 Snow Fix> <ATS folder> <ATS Snow Fix>

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use flate2::Compression;
use rayon::prelude::*;
use serde::Serialize;
use snow_fix_installer::game::Game;
use snow_fix_installer::hashfs::{Archive, Entry};
use snow_fix_installer::package::PackedFile;
use snow_fix_installer::patch::{FilePatch, PatchPart, PatchSet, diff};
use snow_fix_installer::payload::encode;
use snow_fix_installer::services::game_version;

const MAP_FOLDER: &str = "map/";
const METADATA_FILES: [&str; 3] = ["manifest.sii", "description.txt", "mod_icon.jpg"];

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// A game archive, indexed by file size so originals can be found by content.
struct Source {
    name: String,
    archive: Archive,
    names: HashSet<String>,
    by_size: HashMap<u32, Vec<Entry>>,
}

/// Finished mod files of one game, split by how they are stored.
struct SnowFix {
    game: Game,
    game_folder: PathBuf,
    folder: PathBuf,
    map_files: Vec<String>,
    asset_files: Vec<String>,
}

fn main() -> Result<()> {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let (pairs, rest) = arguments.as_chunks::<2>();
    if pairs.len() != Game::ALL.len() || !rest.is_empty() {
        return Err(
            "usage: build_payload <ETS2 folder> <ETS2 Snow Fix> <ATS folder> <ATS Snow Fix>".into(),
        );
    }
    let mods: Vec<SnowFix> = Game::ALL
        .into_iter()
        .zip(pairs)
        .map(|(game, [game_folder, folder])| SnowFix::open(game, game_folder, folder))
        .collect::<Result<_>>()?;

    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = project.join("payload");
    let shared = shared_files(&mods)?;
    write(&output.join("shared.bin"), &pack(&mods[0].folder, &shared)?)?;

    for snow_fix in &mods {
        println!("{}", snow_fix.game.name());
        let version = game_version::read(snow_fix.game, &snow_fix.game_folder)?;
        let patches = build_patches(
            &snow_fix.game_folder,
            &snow_fix.folder,
            &snow_fix.map_files,
            version.major_minor(),
        )?;
        let own: Vec<String> = snow_fix
            .asset_files
            .iter()
            .filter(|path| !shared.contains(path))
            .cloned()
            .collect();
        let mut assets = metadata(&project.join("package").join(snow_fix.game.id()))?;
        assets.extend(pack(&snow_fix.folder, &own)?);

        let folder = output.join(snow_fix.game.id());
        write(&folder.join("patches.bin"), &patches)?;
        write(&folder.join("assets.bin"), &assets)?;
    }
    Ok(())
}

impl SnowFix {
    fn open(game: Game, game_folder: &Path, folder: &Path) -> Result<Self> {
        if !game.is_in(game_folder) {
            return Err(format!("{} is not in {}", game.name(), game_folder.display()).into());
        }
        let (map_files, asset_files) = list_files(folder, folder)?
            .into_iter()
            .filter(|path| !METADATA_FILES.contains(&path.as_str()))
            .partition(|path| path.starts_with(MAP_FOLDER));
        Ok(Self {
            game,
            game_folder: game_folder.to_owned(),
            folder: folder.to_owned(),
            map_files,
            asset_files,
        })
    }
}

/// Assets that are the same in every game.
fn shared_files(mods: &[SnowFix]) -> Result<Vec<String>> {
    let (first, others) = mods.split_first().ok_or("no games")?;
    let mut shared = Vec::new();
    'files: for path in &first.asset_files {
        for other in others {
            if !other.asset_files.contains(path)
                || fs::read(first.folder.join(path))? != fs::read(other.folder.join(path))?
            {
                continue 'files;
            }
        }
        shared.push(path.clone());
    }
    Ok(shared)
}

fn write<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let data = encode(value)?;
    println!("{}: {} KB", path.display(), data.len() / 1024);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(fs::write(path, data)?)
}

fn build_patches(
    game: &Path,
    snow_fix: &Path,
    files: &[String],
    game_version: String,
) -> Result<PatchSet> {
    let sources = open_sources(game, files)?;
    let matches: Vec<(usize, FilePatch)> = files
        .par_iter()
        .map(|path| find_patch(&sources, path, &fs::read(snow_fix.join(path))?))
        .collect::<Result<_>>()?;

    let mut grouped: Vec<Vec<FilePatch>> = sources.iter().map(|_| Vec::new()).collect();
    for (source, patch) in matches {
        grouped[source].push(patch);
    }
    let parts = sources
        .into_iter()
        .zip(grouped)
        .filter(|(_, files)| !files.is_empty())
        .map(|(source, files)| {
            let changed: usize = files
                .iter()
                .flat_map(|f| &f.edits)
                .map(|e| e.bytes.len())
                .sum();
            println!(
                "{}: {} files, {changed} changed bytes",
                source.name,
                files.len()
            );
            let mount = if source.name.starts_with("dlc_") {
                source.name.clone()
            } else {
                "base".into()
            };
            PatchPart {
                archive: source.name,
                mount,
                files,
            }
        })
        .collect();
    Ok(PatchSet {
        game_version,
        parts,
    })
}

/// Opens every game archive that lists at least one of the wanted files.
fn open_sources(game: &Path, files: &[String]) -> Result<Vec<Source>> {
    let wanted: HashSet<&str> = files.iter().map(|path| file_name(path)).collect();
    let mut sources = Vec::new();
    for item in fs::read_dir(game)? {
        let path = item?.path();
        if path.extension().is_none_or(|extension| extension != "scs") {
            continue;
        }
        let archive = Archive::open(&path)?;
        let names = archive.file_names()?;
        if !names.iter().any(|name| wanted.contains(name.as_str())) {
            continue;
        }
        let mut by_size: HashMap<u32, Vec<Entry>> = HashMap::new();
        for entry in archive.files() {
            by_size.entry(entry.size).or_default().push(*entry);
        }
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        sources.push(Source {
            name,
            archive,
            names,
            by_size,
        });
    }
    sources.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sources)
}

/// Finds the original that needs the fewest changed bytes to become `patched`.
fn find_patch(sources: &[Source], path: &str, patched: &[u8]) -> Result<(usize, FilePatch)> {
    let mut best: Option<(usize, usize, u64, Vec<u8>)> = None;
    for (index, source) in sources.iter().enumerate() {
        if !source.names.contains(file_name(path)) {
            continue;
        }
        for entry in source
            .by_size
            .get(&(patched.len() as u32))
            .into_iter()
            .flatten()
        {
            let original = source.archive.read(entry)?;
            let changed = original.iter().zip(patched).filter(|(a, b)| a != b).count();
            if best.as_ref().is_none_or(|(fewest, ..)| changed < *fewest) {
                best = Some((changed, index, entry.key, original));
            }
        }
    }
    let (changed, index, key, original) =
        best.ok_or_else(|| format!("{path}: no original of the same size"))?;
    if changed * 10 > patched.len() {
        return Err(format!("{path}: closest original differs in {changed} bytes").into());
    }
    let patch = FilePatch {
        path: path.to_owned(),
        key,
        original_crc: crc32fast::hash(&original),
        patched_crc: crc32fast::hash(patched),
        edits: diff(&original, patched),
    };
    Ok((index, patch))
}

fn metadata(folder: &Path) -> Result<Vec<PackedFile>> {
    let pack = |name: &str| -> Result<PackedFile> {
        let content = fs::read(folder.join(name))?;
        Ok(PackedFile::new(name.into(), &content, Compression::best())?)
    };
    METADATA_FILES.into_iter().map(pack).collect()
}

fn pack(folder: &Path, files: &[String]) -> Result<Vec<PackedFile>> {
    files
        .par_iter()
        .map(|path| {
            let content = fs::read(folder.join(path))?;
            let path = format!("base/{path}");
            Ok(PackedFile::new(path, &content, Compression::best())?)
        })
        .collect()
}

fn list_files(root: &Path, folder: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    for item in fs::read_dir(folder)? {
        let path = item?.path();
        if path.is_dir() {
            files.extend(list_files(root, &path)?);
        } else {
            files.push(
                path.strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    files.sort();
    Ok(files)
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
