use std::path::{Path, PathBuf};
use std::io::{BufRead, Write};
use chrono::{DateTime, Utc};
use crate::run::{RunId, RunStatus};
use crate::error::Result;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RunIndexEntry {
    pub id: RunId,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    pub tags: Vec<String>,
    pub status: RunStatus,
    pub step_count: usize,
    pub total_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_estimate_usd: Option<f64>,
}

pub struct RunIndex {
    index_path: PathBuf,
}

impl RunIndex {
    pub fn new(pearity_dir: &Path) -> Self {
        Self {
            index_path: pearity_dir.join("index").join("runs.idx"),
        }
    }

    pub fn append(&self, entry: &RunIndexEntry) -> Result<()> {
        if let Some(parent) = self.index_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.index_path)?;
        let line = serde_json::to_string(entry)?;
        writeln!(file, "{}", line)?;
        Ok(())
    }

    pub fn list_all(&self) -> Result<Vec<RunIndexEntry>> {
        if !self.index_path.exists() {
            return Ok(vec![]);
        }
        let file = std::fs::File::open(&self.index_path)?;
        let reader = std::io::BufReader::new(file);
        let mut entries = Vec::new();
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let entry: RunIndexEntry = serde_json::from_str(trimmed)?;
            entries.push(entry);
        }
        Ok(entries)
    }

    pub fn filter_by_branch(&self, branch: &str) -> Result<Vec<RunIndexEntry>> {
        let all = self.list_all()?;
        Ok(all
            .into_iter()
            .filter(|e| e.branch.as_deref() == Some(branch))
            .collect())
    }

    pub fn filter_by_tag(&self, tag: &str) -> Result<Vec<RunIndexEntry>> {
        let all = self.list_all()?;
        Ok(all
            .into_iter()
            .filter(|e| e.tags.iter().any(|t| t == tag))
            .collect())
    }

    pub fn last_n(&self, n: usize) -> Result<Vec<RunIndexEntry>> {
        let all = self.list_all()?;
        let len = all.len();
        if n >= len {
            Ok(all)
        } else {
            Ok(all.into_iter().skip(len - n).collect())
        }
    }
}
