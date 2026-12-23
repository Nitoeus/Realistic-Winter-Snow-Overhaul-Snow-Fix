//! Read-only access to version 2 SCS "HashFS" archives (`.scs`).

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::fs::FileExt;
use std::path::Path;

use flate2::read::{DeflateDecoder, ZlibDecoder};
use thiserror::Error;

const MAGIC: &[u8; 4] = b"SCS#";
const SUPPORTED_VERSION: u16 = 2;
const HEADER_LEN: usize = 44;
const ENTRY_LEN: usize = 16;
const METADATA_LEN: usize = 4;
const BLOCK_SIZE: u64 = 16;
const KIND_FILE: u8 = 128;
const KIND_DIRECTORY: u8 = 129;
const LENGTH_MASK: u32 = 0x0fff_ffff;

#[derive(Debug, Error)]
pub enum HashFsError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("not an SCS archive")]
    NotAnArchive,
    #[error("unsupported archive version {0}")]
    UnsupportedVersion(u16),
    #[error("unsupported compression method {0}")]
    UnsupportedCompression(u32),
    #[error("the archive is damaged")]
    Damaged,
}

/// Location of one file or directory listing inside an archive.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub key: u64,
    pub size: u32,
    stored_len: u32,
    offset: u64,
    compression: u32,
}

pub struct Archive {
    file: File,
    files: HashMap<u64, Entry>,
    directories: Vec<Entry>,
}

impl Archive {
    pub fn open(path: &Path) -> Result<Self, HashFsError> {
        let file = File::open(path)?;
        let header = read_at(&file, 0, HEADER_LEN)?;
        if &header[..4] != MAGIC {
            return Err(HashFsError::NotAnArchive);
        }
        let version = u16::from_le_bytes([header[4], header[5]]);
        if version != SUPPORTED_VERSION {
            return Err(HashFsError::UnsupportedVersion(version));
        }

        let entry_count = u32_at(&header, 12)? as usize;
        let entry_table_len = u32_at(&header, 16)? as usize;
        let metadata_count = u32_at(&header, 20)? as usize;
        let metadata_table_len = u32_at(&header, 24)? as usize;
        let entry_table = inflate_zlib(
            &read_at(&file, u64_at(&header, 28)?, entry_table_len)?,
            entry_count * ENTRY_LEN,
        )?;
        let metadata = inflate_zlib(
            &read_at(&file, u64_at(&header, 36)?, metadata_table_len)?,
            metadata_count * METADATA_LEN,
        )?;

        let mut archive = Self {
            file,
            files: HashMap::new(),
            directories: Vec::new(),
        };
        for raw in entry_table.as_chunks::<ENTRY_LEN>().0 {
            archive.index_entry(raw, &metadata)?;
        }
        Ok(archive)
    }

    pub fn files(&self) -> impl Iterator<Item = &Entry> {
        self.files.values()
    }

    pub fn find(&self, key: u64) -> Option<&Entry> {
        self.files.get(&key)
    }

    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>, HashFsError> {
        let stored = read_at(&self.file, entry.offset, entry.stored_len as usize)?;
        let size = entry.size as usize;
        match entry.compression {
            0 => Ok(stored),
            1 => inflate_zlib(&stored, size),
            2 => inflate(DeflateDecoder::new(stored.as_slice()), size),
            other => Err(HashFsError::UnsupportedCompression(other)),
        }
    }

    /// Names (without folders) of every file mentioned in a directory listing.
    pub fn file_names(&self) -> Result<HashSet<String>, HashFsError> {
        let mut names = HashSet::new();
        for directory in &self.directories {
            for name in parse_listing(&self.read(directory)?)? {
                if !name.starts_with('/') {
                    names.insert(name);
                }
            }
        }
        Ok(names)
    }

    fn index_entry(&mut self, raw: &[u8; ENTRY_LEN], metadata: &[u8]) -> Result<(), HashFsError> {
        let key = u64_at(raw, 0)?;
        let first = u32_at(raw, 8)? as usize;
        let count = u16::from_le_bytes([raw[12], raw[13]]) as usize;
        for index in first..first + count {
            let reference = u32_at(metadata, index * METADATA_LEN)?;
            let kind = (reference >> 24) as u8;
            if kind != KIND_FILE && kind != KIND_DIRECTORY {
                continue;
            }
            let base = (reference & 0x00ff_ffff) as usize * METADATA_LEN;
            let stored = u32_at(metadata, base)?;
            let size = u32_at(metadata, base + 4)? & LENGTH_MASK;
            let compression = stored >> 28;
            let entry = Entry {
                key,
                size,
                stored_len: if compression == 0 {
                    size
                } else {
                    stored & LENGTH_MASK
                },
                offset: u64::from(u32_at(metadata, base + 12)?) * BLOCK_SIZE,
                compression,
            };
            if kind == KIND_DIRECTORY {
                self.directories.push(entry);
            } else {
                self.files.insert(key, entry);
            }
        }
        Ok(())
    }
}

/// A listing is a count, one length byte per name, then the names themselves.
fn parse_listing(data: &[u8]) -> Result<Vec<String>, HashFsError> {
    let count = u32_at(data, 0)? as usize;
    let lengths = data.get(4..4 + count).ok_or(HashFsError::Damaged)?;
    let mut position = 4 + count;
    let mut names = Vec::with_capacity(count);
    for &length in lengths {
        let end = position + usize::from(length);
        let name = data.get(position..end).ok_or(HashFsError::Damaged)?;
        names.push(String::from_utf8_lossy(name).into_owned());
        position = end;
    }
    Ok(names)
}

fn read_at(file: &File, offset: u64, len: usize) -> Result<Vec<u8>, HashFsError> {
    let mut buffer = vec![0; len];
    let mut filled = 0;
    while filled < len {
        match file.seek_read(&mut buffer[filled..], offset + filled as u64)? {
            0 => return Err(HashFsError::Damaged),
            read => filled += read,
        }
    }
    Ok(buffer)
}

fn inflate_zlib(stored: &[u8], size: usize) -> Result<Vec<u8>, HashFsError> {
    inflate(ZlibDecoder::new(stored), size)
}

fn inflate(mut decoder: impl Read, size: usize) -> Result<Vec<u8>, HashFsError> {
    let mut data = Vec::with_capacity(size);
    decoder
        .read_to_end(&mut data)
        .map_err(|_| HashFsError::Damaged)?;
    if data.len() != size {
        return Err(HashFsError::Damaged);
    }
    Ok(data)
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32, HashFsError> {
    let bytes = data.get(offset..offset + 4).ok_or(HashFsError::Damaged)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn u64_at(data: &[u8], offset: usize) -> Result<u64, HashFsError> {
    let low = u64::from(u32_at(data, offset)?);
    let high = u64::from(u32_at(data, offset + 4)?);
    Ok(high << 32 | low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_is_split_by_length_bytes() {
        let mut data = 2u32.to_le_bytes().to_vec();
        data.extend([4, 5]);
        data.extend(b"/mapa.sii");
        assert_eq!(parse_listing(&data).unwrap(), ["/map", "a.sii"]);
    }

    #[test]
    fn truncated_listing_is_rejected() {
        let mut data = 1u32.to_le_bytes().to_vec();
        data.extend([9]);
        data.extend(b"abc");
        assert!(matches!(parse_listing(&data), Err(HashFsError::Damaged)));
    }
}
