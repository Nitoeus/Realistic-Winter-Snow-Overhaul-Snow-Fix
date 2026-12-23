//! Patch format: only the bytes that differ from the original game file.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PatchSet {
    /// Major and minor game version the patches were made for, e.g. `1.62`.
    pub game_version: String,
    pub parts: Vec<PatchPart>,
}

/// All patches whose originals live in the same game archive.
#[derive(Debug, Serialize, Deserialize)]
pub struct PatchPart {
    /// Archive name without extension, e.g. `dlc_iberia`.
    pub archive: String,
    /// Package folder the game mounts: `base`, or `dlc_*` when that DLC is owned.
    pub mount: String,
    pub files: Vec<FilePatch>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilePatch {
    pub path: String,
    /// Key of the original file in the archive's entry table.
    pub key: u64,
    pub original_crc: u32,
    pub patched_crc: u32,
    pub edits: Vec<Edit>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edit {
    /// Unchanged bytes between the previous edit and this one.
    pub skip: u32,
    pub bytes: Vec<u8>,
}

impl FilePatch {
    /// Turns the original into the patched file, or returns `None` when the
    /// original is not the exact file this patch was made for.
    pub fn apply(&self, mut data: Vec<u8>) -> Option<Vec<u8>> {
        if crc32fast::hash(&data) != self.original_crc {
            return None;
        }
        let mut position = 0;
        for edit in &self.edits {
            position += edit.skip as usize;
            let end = position + edit.bytes.len();
            data.get_mut(position..end)?.copy_from_slice(&edit.bytes);
            position = end;
        }
        (crc32fast::hash(&data) == self.patched_crc).then_some(data)
    }
}

/// Lists the changed bytes between two files of equal length.
pub fn diff(original: &[u8], patched: &[u8]) -> Vec<Edit> {
    let mut edits: Vec<Edit> = Vec::new();
    let mut previous_end = 0;
    for (position, (old, new)) in original.iter().zip(patched).enumerate() {
        if old == new {
            continue;
        }
        match edits.last_mut() {
            Some(edit) if previous_end == position => edit.bytes.push(*new),
            _ => edits.push(Edit {
                skip: (position - previous_end) as u32,
                bytes: vec![*new],
            }),
        }
        previous_end = position + 1;
    }
    edits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch_between(original: &[u8], patched: &[u8]) -> FilePatch {
        FilePatch {
            path: String::new(),
            key: 0,
            original_crc: crc32fast::hash(original),
            patched_crc: crc32fast::hash(patched),
            edits: diff(original, patched),
        }
    }

    #[test]
    fn adjacent_changes_become_one_edit() {
        let edits = diff(b"abcdefgh", b"aXYdefgZ");
        assert_eq!(
            edits,
            [
                Edit {
                    skip: 1,
                    bytes: b"XY".to_vec()
                },
                Edit {
                    skip: 4,
                    bytes: b"Z".to_vec()
                }
            ]
        );
    }

    #[test]
    fn patch_restores_the_patched_file() {
        for (original, patched) in [
            (&b"grass road grass"[..], &b"snowy road snowy"[..]),
            (b"same", b"same"),
            (b"ab", b"xb"),
        ] {
            let patch = patch_between(original, patched);
            assert_eq!(patch.apply(original.to_vec()).as_deref(), Some(patched));
        }
    }

    #[test]
    fn different_original_is_refused() {
        let patch = patch_between(b"grass", b"snowy");
        assert_eq!(patch.apply(b"gravel".to_vec()), None);
    }
}
