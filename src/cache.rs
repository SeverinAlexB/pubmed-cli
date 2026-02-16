use crate::error::PubmedError;
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub struct Cache {
    dir: PathBuf,
    read_enabled: bool,
}

pub struct CacheHit<T> {
    pub data: T,
    pub cached_at: SystemTime,
}

const CACHE_TTL: Duration = Duration::from_secs(365 * 24 * 60 * 60); // 1 year

impl Cache {
    pub fn new(cache_dir: PathBuf, no_cache: bool) -> Self {
        Self {
            dir: cache_dir,
            read_enabled: !no_cache,
        }
    }

    pub fn get_article<T: DeserializeOwned>(&self, pmid: &str) -> Option<CacheHit<T>> {
        if !self.read_enabled {
            return None;
        }
        let path = self.dir.join(format!("article_{}.json", pmid));
        self.read_cached(&path)
    }

    pub fn set_article<T: Serialize>(&self, pmid: &str, data: &T) -> Result<(), PubmedError> {
        let path = self.dir.join(format!("article_{}.json", pmid));
        self.write_cached(&path, data)
    }

    pub fn get_search<T: DeserializeOwned>(&self, cache_key: &str) -> Option<CacheHit<T>> {
        if !self.read_enabled {
            return None;
        }
        let path = self.dir.join(format!("search_{}.json", cache_key));
        self.read_cached(&path)
    }

    pub fn set_search<T: Serialize>(&self, cache_key: &str, data: &T) -> Result<(), PubmedError> {
        let path = self.dir.join(format!("search_{}.json", cache_key));
        self.write_cached(&path, data)
    }

    pub fn search_cache_key(query: &str, filters: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(query.as_bytes());
        hasher.update(b"\0");
        hasher.update(filters.as_bytes());
        let result = hasher.finalize();
        hex::encode(&result[..8])
    }

    fn read_cached<T: DeserializeOwned>(&self, path: &Path) -> Option<CacheHit<T>> {
        let metadata = std::fs::metadata(path).ok()?;
        let modified = metadata.modified().ok()?;
        let age = SystemTime::now().duration_since(modified).ok()?;
        if age > CACHE_TTL {
            tracing::debug!("Cache expired for {}", path.display());
            return None;
        }
        let content = std::fs::read_to_string(path).ok()?;
        match serde_json::from_str(&content) {
            Ok(data) => {
                tracing::info!("Cache hit for {}", path.display());
                Some(CacheHit {
                    data,
                    cached_at: modified,
                })
            }
            Err(e) => {
                tracing::warn!("Cache parse error for {}: {}", path.display(), e);
                None
            }
        }
    }

    fn write_cached<T: Serialize>(&self, path: &Path, data: &T) -> Result<(), PubmedError> {
        std::fs::create_dir_all(&self.dir)
            .map_err(|e| PubmedError::Cache(format!("Failed to create cache dir: {}", e)))?;
        let content = serde_json::to_string_pretty(data)?;
        std::fs::write(path, content)
            .map_err(|e| PubmedError::Cache(format!("Failed to write cache: {}", e)))?;
        tracing::debug!("Cached to {}", path.display());
        Ok(())
    }
}
