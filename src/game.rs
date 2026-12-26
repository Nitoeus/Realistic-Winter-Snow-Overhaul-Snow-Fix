//! The supported games and what differs between them.

use std::path::Path;

/// Map archive that both games ship with.
const MAP_ARCHIVE: &str = "base_map.scs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    Ets2,
    Ats,
}

impl Game {
    pub const ALL: [Self; 2] = [Self::Ets2, Self::Ats];

    /// Short name used for payload folders and interface texts.
    pub fn id(self) -> &'static str {
        match self {
            Self::Ets2 => "ets2",
            Self::Ats => "ats",
        }
    }

    /// Full name; Steam and the Documents folder use it as well.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ets2 => "Euro Truck Simulator 2",
            Self::Ats => "American Truck Simulator",
        }
    }

    pub fn executable(self) -> &'static str {
        match self {
            Self::Ets2 => "bin/win_x64/eurotrucks2.exe",
            Self::Ats => "bin/win_x64/amtrucks.exe",
        }
    }

    pub fn is_in(self, folder: &Path) -> bool {
        folder.join(self.executable()).is_file() && folder.join(MAP_ARCHIVE).is_file()
    }

    /// The game installed in `folder`, if there is one.
    pub fn detect(folder: &Path) -> Option<Self> {
        Self::ALL.into_iter().find(|game| game.is_in(folder))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn games_are_told_apart_by_their_executable() {
        for game in Game::ALL {
            let folder =
                std::env::temp_dir().join(format!("snow-fix-{}-{}", game.id(), std::process::id()));
            let executable = folder.join(game.executable());
            fs::create_dir_all(executable.parent().unwrap()).unwrap();
            fs::write(&executable, "").unwrap();
            assert_eq!(Game::detect(&folder), None, "the map is missing");

            fs::write(folder.join(MAP_ARCHIVE), "").unwrap();
            assert_eq!(Game::detect(&folder), Some(game));
            fs::remove_dir_all(&folder).unwrap();
        }
    }
}
