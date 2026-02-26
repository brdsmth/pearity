use std::path::{Path, PathBuf};
use crate::run::RunId;
use crate::hash::ContentHash;
use crate::error::Result;

pub struct RefStore {
    refs_dir: PathBuf,
}

impl RefStore {
    pub fn new(pearity_dir: &Path) -> Self {
        Self {
            refs_dir: pearity_dir.join("refs"),
        }
    }

    fn ref_path(&self, ref_path: &str) -> PathBuf {
        // Convert ref path (e.g. "heads/main") to a filesystem path
        let sanitized = ref_path.replace('/', std::path::MAIN_SEPARATOR_STR);
        self.refs_dir.join(sanitized)
    }

    pub fn set(&self, path: &str, run_id: &RunId) -> Result<()> {
        let file_path = self.ref_path(path);
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&file_path, run_id.as_str())?;
        Ok(())
    }

    pub fn get(&self, path: &str) -> Result<Option<RunId>> {
        let file_path = self.ref_path(path);
        if !file_path.exists() {
            return Ok(None);
        }
        let content = std::fs::read_to_string(&file_path)?;
        Ok(Some(ContentHash(content.trim().to_string())))
    }

    pub fn list(&self, prefix: &str) -> Result<Vec<String>> {
        let base = self.ref_path(prefix);
        if !base.exists() {
            return Ok(vec![]);
        }

        let mut results = Vec::new();
        collect_refs(&base, &self.refs_dir, &mut results)?;
        results.sort();
        Ok(results)
    }

    pub fn delete(&self, path: &str) -> Result<()> {
        let file_path = self.ref_path(path);
        if file_path.exists() {
            std::fs::remove_file(&file_path)?;
        }
        Ok(())
    }

    // Convenience helpers
    pub fn set_branch(&self, name: &str, id: &RunId) -> Result<()> {
        self.set(&format!("heads/{}", name), id)
    }

    pub fn get_branch(&self, name: &str) -> Result<Option<RunId>> {
        self.get(&format!("heads/{}", name))
    }

    pub fn set_tag(&self, name: &str, id: &RunId) -> Result<()> {
        self.set(&format!("tags/{}", name), id)
    }

    pub fn get_tag(&self, name: &str) -> Result<Option<RunId>> {
        self.get(&format!("tags/{}", name))
    }

    pub fn set_promotion(&self, stage: &str, id: &RunId) -> Result<()> {
        self.set(&format!("promotions/{}", stage), id)
    }

    pub fn get_promotion(&self, stage: &str) -> Result<Option<RunId>> {
        self.get(&format!("promotions/{}", stage))
    }

    pub fn list_branches(&self) -> Result<Vec<String>> {
        let heads_dir = self.refs_dir.join("heads");
        if !heads_dir.exists() {
            return Ok(vec![]);
        }
        let mut results = Vec::new();
        collect_refs(&heads_dir, &heads_dir, &mut results)?;
        results.sort();
        Ok(results)
    }

    pub fn list_tags(&self) -> Result<Vec<String>> {
        let tags_dir = self.refs_dir.join("tags");
        if !tags_dir.exists() {
            return Ok(vec![]);
        }
        let mut results = Vec::new();
        collect_refs(&tags_dir, &tags_dir, &mut results)?;
        results.sort();
        Ok(results)
    }

    pub fn list_promotions(&self) -> Result<Vec<String>> {
        let promo_dir = self.refs_dir.join("promotions");
        if !promo_dir.exists() {
            return Ok(vec![]);
        }
        let mut results = Vec::new();
        collect_refs(&promo_dir, &promo_dir, &mut results)?;
        // Filter out .history.json files
        results.retain(|r| !r.ends_with(".history.json") && !r.contains(".history"));
        results.sort();
        Ok(results)
    }
}

fn collect_refs(dir: &Path, base: &Path, results: &mut Vec<String>) -> Result<()> {
    if !dir.is_dir() {
        // It's a file — record it relative to base
        if let Ok(rel) = dir.strip_prefix(base) {
            let s = rel.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
            results.push(s);
        }
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_refs(&path, base, results)?;
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(base) {
                let s = rel.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
                results.push(s);
            }
        }
    }
    Ok(())
}
