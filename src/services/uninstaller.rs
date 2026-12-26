//! Removes the Snow Fix package from the mod folder.

use std::fs;
use std::io;
use std::path::Path;

use super::installer::PACKAGE_NAME;

/// Deletes only the Snow Fix package; a package that is already gone is fine.
pub fn uninstall(mod_folder: &Path) -> io::Result<()> {
    match fs::remove_file(mod_folder.join(PACKAGE_NAME)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("snow-fix-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn removes_only_the_snow_fix_package() {
        let folder = test_folder("uninstall");
        let package = folder.join(PACKAGE_NAME);
        let main_mod = folder.join("Realistic Winter & Snow Overhaul.scs");
        fs::write(&package, "snow fix").unwrap();
        fs::write(&main_mod, "main mod").unwrap();

        uninstall(&folder).unwrap();

        assert!(!package.exists());
        assert_eq!(fs::read(&main_mod).unwrap(), b"main mod");
        uninstall(&folder).expect("removing twice is harmless");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn reports_a_package_that_is_in_use() {
        use std::os::windows::fs::OpenOptionsExt;

        let folder = test_folder("uninstall-in-use");
        let package = folder.join(PACKAGE_NAME);
        fs::write(&package, "snow fix").unwrap();
        let open = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&package)
            .unwrap();

        assert!(uninstall(&folder).is_err());
        assert!(package.exists());

        drop(open);
        fs::remove_dir_all(&folder).unwrap();
    }
}
