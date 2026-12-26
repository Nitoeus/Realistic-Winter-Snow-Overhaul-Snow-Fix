//! Encoding of the data files that are embedded into the installer.

use std::io::{self, Read, Write};
use std::sync::Arc;

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::game::Game;
use crate::package::PackedFile;
use crate::patch::PatchSet;

/// Everything the installer needs for one game, besides the player's own files.
pub struct Payload {
    pub game: Game,
    pub patches: PatchSet,
    /// Mod metadata and textures only this game needs.
    pub assets: Vec<PackedFile>,
    /// Textures every game needs, embedded only once.
    pub shared: Arc<Vec<PackedFile>>,
}

impl Payload {
    pub fn decode(
        game: Game,
        patches: &[u8],
        assets: &[u8],
        shared: Arc<Vec<PackedFile>>,
    ) -> io::Result<Self> {
        Ok(Self {
            game,
            patches: decode(patches)?,
            assets: decode(assets)?,
            shared,
        })
    }

    /// Files that go into the package as they are.
    pub fn files(&self) -> impl Iterator<Item = &PackedFile> {
        self.assets.iter().chain(self.shared.iter())
    }
}

pub fn decode_shared(data: &[u8]) -> io::Result<Arc<Vec<PackedFile>>> {
    decode(data).map(Arc::new)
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
