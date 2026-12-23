//! Finds the game folder and the folder the game loads mods from.

use std::fs;
use std::path::{Path, PathBuf};

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use super::game_version::GAME_EXECUTABLE;

const GAME_FOLDER: &str = "Euro Truck Simulator 2";

pub fn find_game() -> Option<PathBuf> {
    steam_folders()
        .into_iter()
        .flat_map(|steam| {
            let list = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf"));
            let mut libraries = parse_libraries(&list.unwrap_or_default());
            libraries.insert(0, steam);
            libraries
        })
        .map(|library| library.join("steamapps/common").join(GAME_FOLDER))
        .find(|game| is_game_folder(game))
        // Steam mixes both slash styles; rebuilding the path makes it readable.
        .map(|game| game.components().collect())
}

pub fn is_game_folder(folder: &Path) -> bool {
    folder.join(GAME_EXECUTABLE).is_file() && folder.join("base_map.scs").is_file()
}

pub fn mod_folder() -> Option<PathBuf> {
    Some(dirs::document_dir()?.join(GAME_FOLDER).join("mod"))
}

fn steam_folders() -> Vec<PathBuf> {
    let sources = [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
    ];
    sources
        .into_iter()
        .filter_map(|(root, key, value)| {
            RegKey::predef(root)
                .open_subkey(key)
                .ok()?
                .get_value::<String, _>(value)
                .ok()
        })
        .map(PathBuf::from)
        .collect()
}

/// Extracts the `"path"` values of Steam's library list.
fn parse_libraries(list: &str) -> Vec<PathBuf> {
    list.lines()
        .filter_map(|line| line.trim().strip_prefix("\"path\""))
        .map(|value| PathBuf::from(value.trim().trim_matches('"').replace(r"\\", r"\")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_paths_are_unescaped() {
        let list = "\"0\"\n{\n\t\"path\"\t\t\"D:\\\\Steam Library\"\n\t\"label\"\t\t\"\"\n}";
        assert_eq!(parse_libraries(list), [PathBuf::from(r"D:\Steam Library")]);
    }
}
