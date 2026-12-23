//! Reads the game version from the game executable.

use std::ffi::c_void;
use std::fmt;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};

pub const GAME_EXECUTABLE: &str = "bin/win_x64/eurotrucks2.exe";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameVersion {
    parts: [u16; 4],
}

impl GameVersion {
    pub fn major_minor(&self) -> String {
        format!("{}.{}", self.parts[0], self.parts[1])
    }
}

impl fmt::Display for GameVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch, build] = self.parts;
        write!(formatter, "{major}.{minor}.{patch}.{build}")
    }
}

pub fn read(game: &Path) -> io::Result<GameVersion> {
    let executable: Vec<u16> = game
        .join(GAME_EXECUTABLE)
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();

    // SAFETY: `executable` is a null-terminated UTF-16 string that outlives the call.
    let size = unsafe { GetFileVersionInfoSizeW(executable.as_ptr(), ptr::null_mut()) };
    if size == 0 {
        return Err(io::Error::last_os_error());
    }

    let mut data = vec![0u8; size as usize];
    // SAFETY: `data` holds exactly `size` writable bytes.
    let loaded =
        unsafe { GetFileVersionInfoW(executable.as_ptr(), 0, size, data.as_mut_ptr().cast()) };
    if loaded == 0 {
        return Err(io::Error::last_os_error());
    }

    let root = [u16::from(b'\\'), 0];
    let mut value: *mut c_void = ptr::null_mut();
    let mut length = 0;
    // SAFETY: `data` was filled by GetFileVersionInfoW and `root` is null-terminated.
    let found =
        unsafe { VerQueryValueW(data.as_ptr().cast(), root.as_ptr(), &mut value, &mut length) };
    if found == 0 || value.is_null() || (length as usize) < size_of::<VS_FIXEDFILEINFO>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the game has no version information",
        ));
    }

    // SAFETY: `value` points into `data`, which holds a complete VS_FIXEDFILEINFO there.
    let info = unsafe { ptr::read_unaligned(value.cast::<VS_FIXEDFILEINFO>()) };
    let high = |value: u32| (value >> 16) as u16;
    let low = |value: u32| (value & 0xffff) as u16;
    Ok(GameVersion {
        parts: [
            high(info.dwFileVersionMS),
            low(info.dwFileVersionMS),
            high(info.dwFileVersionLS),
            low(info.dwFileVersionLS),
        ],
    })
}
