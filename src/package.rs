//! Minimal zip writer for `.scs` mod packages.
//!
//! Files are compressed separately from writing, so callers can compress in
//! parallel and write the results in order.

use std::io::{self, Write};

use flate2::Compression;
use flate2::write::DeflateEncoder;
use serde::{Deserialize, Serialize};

const LOCAL_HEADER: u32 = 0x0403_4b50;
const CENTRAL_HEADER: u32 = 0x0201_4b50;
const END_OF_DIRECTORY: u32 = 0x0605_4b50;
const VERSION_NEEDED: u16 = 20;
const METHOD_DEFLATE: u16 = 8;
/// 1 January 1980, the earliest date a zip can hold; keeps builds reproducible.
const FIXED_DATE: u16 = 0x0021;

/// A deflated file, ready to be written into a package.
#[derive(Debug, Serialize, Deserialize)]
pub struct PackedFile {
    pub path: String,
    crc: u32,
    size: u32,
    data: Vec<u8>,
}

impl PackedFile {
    pub fn new(path: String, content: &[u8], level: Compression) -> io::Result<Self> {
        let mut encoder = DeflateEncoder::new(Vec::with_capacity(content.len() / 2), level);
        encoder.write_all(content)?;
        Ok(Self {
            path,
            crc: crc32fast::hash(content),
            size: to_u32(content.len() as u64)?,
            data: encoder.finish()?,
        })
    }

    fn header_fields(&self) -> io::Result<Vec<u8>> {
        let mut fields = Vec::with_capacity(26);
        for value in [VERSION_NEEDED, 0, METHOD_DEFLATE, 0, FIXED_DATE] {
            fields.extend(value.to_le_bytes());
        }
        for value in [self.crc, to_u32(self.data.len() as u64)?, self.size] {
            fields.extend(value.to_le_bytes());
        }
        fields.extend(to_u16(self.path.len())?.to_le_bytes());
        fields.extend(0u16.to_le_bytes());
        Ok(fields)
    }
}

pub struct PackageWriter<W: Write> {
    output: W,
    position: u64,
    directory: Vec<u8>,
    count: usize,
}

impl<W: Write> PackageWriter<W> {
    pub fn new(output: W) -> Self {
        Self {
            output,
            position: 0,
            directory: Vec::new(),
            count: 0,
        }
    }

    pub fn add(&mut self, file: &PackedFile) -> io::Result<()> {
        let fields = file.header_fields()?;
        let offset = to_u32(self.position)?;

        self.write(&LOCAL_HEADER.to_le_bytes())?;
        self.write(&fields)?;
        self.write(file.path.as_bytes())?;
        self.write(&file.data)?;

        self.directory.extend(CENTRAL_HEADER.to_le_bytes());
        self.directory.extend(VERSION_NEEDED.to_le_bytes());
        self.directory.extend(&fields);
        // Comment length, disk number, internal and external attributes.
        self.directory.extend([0; 10]);
        self.directory.extend(offset.to_le_bytes());
        self.directory.extend(file.path.as_bytes());
        self.count += 1;
        Ok(())
    }

    pub fn finish(mut self) -> io::Result<W> {
        let directory = std::mem::take(&mut self.directory);
        let offset = to_u32(self.position)?;
        let count = to_u16(self.count)?.to_le_bytes();

        self.write(&directory)?;
        self.write(&END_OF_DIRECTORY.to_le_bytes())?;
        self.write(&[0; 4])?;
        self.write(&count)?;
        self.write(&count)?;
        self.write(&to_u32(directory.len() as u64)?.to_le_bytes())?;
        self.write(&offset.to_le_bytes())?;
        self.write(&[0; 2])?;
        self.output.flush()?;
        Ok(self.output)
    }

    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.output.write_all(bytes)?;
        self.position += bytes.len() as u64;
        Ok(())
    }
}

fn to_u32(value: u64) -> io::Result<u32> {
    u32::try_from(value).map_err(|_| too_large())
}

fn to_u16(value: usize) -> io::Result<u16> {
    u16::try_from(value).map_err(|_| too_large())
}

fn too_large() -> io::Error {
    io::Error::new(
        io::ErrorKind::FileTooLarge,
        "the package exceeds the zip size limits",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_ends_with_a_directory_that_points_back_to_its_files() {
        let mut writer = PackageWriter::new(Vec::new());
        for name in ["base/a.txt", "base/b.txt"] {
            writer
                .add(&PackedFile::new(name.into(), b"snow", Compression::fast()).unwrap())
                .unwrap();
        }
        let zip = writer.finish().unwrap();

        let end = &zip[zip.len() - 22..];
        assert_eq!(end[..4], END_OF_DIRECTORY.to_le_bytes());
        assert_eq!(end[10..12], 2u16.to_le_bytes());
        let directory = u32::from_le_bytes(end[16..20].try_into().unwrap()) as usize;
        assert_eq!(zip[directory..directory + 4], CENTRAL_HEADER.to_le_bytes());
        assert_eq!(zip[..4], LOCAL_HEADER.to_le_bytes());
    }
}
