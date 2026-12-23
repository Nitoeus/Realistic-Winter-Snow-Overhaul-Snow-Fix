//! Encoding of the data files that are embedded into the installer.

use std::io::{self, Read, Write};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::package::PackedFile;
use crate::patch::PatchSet;

/// Everything the installer needs besides the player's own game files.
pub struct Payload {
    pub patches: PatchSet,
    /// Mod metadata and textures that ship with the installer.
    pub assets: Vec<PackedFile>,
}

impl Payload {
    pub fn decode(patches: &[u8], assets: &[u8]) -> io::Result<Self> {
        Ok(Self {
            patches: decode(patches)?,
            assets: decode(assets)?,
        })
    }
}

pub fn encode<T: Serialize>(value: &T) -> io::Result<Vec<u8>> {
    let raw = postcard::to_stdvec(value).map_err(io::Error::other)?;
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw)?;
    encoder.finish()
}

fn decode<T: DeserializeOwned>(data: &[u8]) -> io::Result<T> {
    let mut raw = Vec::new();
    ZlibDecoder::new(data).read_to_end(&mut raw)?;
    postcard::from_bytes(&raw).map_err(io::Error::other)
}
