use std::path::{Path, PathBuf};
use std::io::{Write, Read};
use flate2::{write::GzEncoder, read::GzDecoder, Compression};
use crate::hash::ContentHash;
use crate::error::Result;

/// The core object-safe storage trait.
pub trait Store: Send + Sync {
    fn put(&self, content: &[u8]) -> Result<ContentHash>;
    fn get(&self, hash: &ContentHash) -> Result<Option<Vec<u8>>>;
    fn has(&self, hash: &ContentHash) -> Result<bool>;
    fn list(&self, prefix: Option<&str>) -> Result<Vec<ContentHash>>;
}

/// Extension trait for convenient JSON serialization/deserialization.
/// This is a separate trait because the generic methods are not dyn-compatible.
pub trait StoreExt: Store {
    fn put_json<T: serde::Serialize>(&self, value: &T) -> Result<ContentHash> {
        let bytes = serde_json::to_vec(value)?;
        self.put(&bytes)
    }

    fn get_json<T: serde::de::DeserializeOwned>(&self, hash: &ContentHash) -> Result<Option<T>> {
        match self.get(hash)? {
            None => Ok(None),
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        }
    }
}

/// Blanket implementation: every type that implements Store also gets StoreExt.
impl<S: Store> StoreExt for S {}

/// Provide put_json / get_json on Arc<dyn Store> by going through raw bytes.
pub fn put_json_dyn<T: serde::Serialize>(store: &dyn Store, value: &T) -> Result<ContentHash> {
    let bytes = serde_json::to_vec(value)?;
    store.put(&bytes)
}

pub fn get_json_dyn<T: serde::de::DeserializeOwned>(
    store: &dyn Store,
    hash: &ContentHash,
) -> Result<Option<T>> {
    match store.get(hash)? {
        None => Ok(None),
        Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
    }
}

pub struct LocalStore {
    pub objects_dir: PathBuf,
}

impl LocalStore {
    pub fn new(pearity_dir: &Path) -> Self {
        Self {
            objects_dir: pearity_dir.join("objects"),
        }
    }

    fn object_path(&self, hash: &ContentHash) -> PathBuf {
        self.objects_dir
            .join(hash.prefix())
            .join(format!("{}.gz", hash.as_str()))
    }
}

impl Store for LocalStore {
    fn put(&self, content: &[u8]) -> Result<ContentHash> {
        // Hash is computed over the raw (uncompressed) content
        let hash = ContentHash::of_bytes(content);
        let path = self.object_path(&hash);

        // Dedup: if file already exists, return existing hash without re-writing
        if path.exists() {
            return Ok(hash);
        }

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Compress with gzip and write
        let file = std::fs::File::create(&path)?;
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(content)?;
        encoder.finish()?;

        Ok(hash)
    }

    fn get(&self, hash: &ContentHash) -> Result<Option<Vec<u8>>> {
        let path = self.object_path(hash);

        if !path.exists() {
            return Ok(None);
        }

        let file = std::fs::File::open(&path)?;
        let mut decoder = GzDecoder::new(file);
        let mut buf = Vec::new();
        decoder.read_to_end(&mut buf)?;

        Ok(Some(buf))
    }

    fn has(&self, hash: &ContentHash) -> Result<bool> {
        Ok(self.object_path(hash).exists())
    }

    fn list(&self, prefix: Option<&str>) -> Result<Vec<ContentHash>> {
        if !self.objects_dir.exists() {
            return Ok(vec![]);
        }

        let mut hashes = Vec::new();

        // Walk the two-level directory structure: objects/<prefix>/<hash>.gz
        for prefix_entry in std::fs::read_dir(&self.objects_dir)? {
            let prefix_entry = prefix_entry?;
            let prefix_path = prefix_entry.path();

            if !prefix_path.is_dir() {
                continue;
            }

            for obj_entry in std::fs::read_dir(&prefix_path)? {
                let obj_entry = obj_entry?;
                let obj_path = obj_entry.path();

                if let Some(stem) = obj_path.file_stem().and_then(|s| s.to_str()) {
                    // stem is the full hash (without .gz)
                    if let Some(filter) = prefix {
                        if !stem.starts_with(filter) {
                            continue;
                        }
                    }
                    hashes.push(ContentHash(stem.to_string()));
                }
            }
        }

        hashes.sort();
        Ok(hashes)
    }
}
