use std::sync::Arc;
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use crate::{
    store::Store,
    refs::RefStore,
    run::RunId,
    error::Result,
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PromotionRecord {
    pub run_id: RunId,
    pub stage: String,
    pub promoted_at: DateTime<Utc>,
}

/// Manages promotion of runs to deployment stages.
/// History is stored as a JSON file at `.pearity/refs/promotions/<stage>.history.json`.
pub struct PromotionEngine {
    store: Arc<dyn Store>,
    ref_store: Arc<RefStore>,
    pearity_dir: PathBuf,
}

impl PromotionEngine {
    pub fn new(store: Arc<dyn Store>, ref_store: Arc<RefStore>, pearity_dir: PathBuf) -> Self {
        Self { store, ref_store, pearity_dir }
    }

    fn history_path(&self, stage: &str) -> PathBuf {
        self.pearity_dir
            .join("refs")
            .join("promotions")
            .join(format!("{}.history.json", stage))
    }

    pub fn promote(&self, run_id: &RunId, stage: &str) -> Result<()> {
        // Update the current promotion pointer
        self.ref_store.set_promotion(stage, run_id)?;

        let record = PromotionRecord {
            run_id: run_id.clone(),
            stage: stage.to_string(),
            promoted_at: Utc::now(),
        };

        let path = self.history_path(stage);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut history: Vec<PromotionRecord> = if path.exists() {
            let data = std::fs::read(&path)?;
            serde_json::from_slice(&data)?
        } else {
            vec![]
        };

        history.push(record);
        let json = serde_json::to_vec(&history)?;
        std::fs::write(&path, json)?;

        Ok(())
    }

    pub fn get_promoted(&self, stage: &str) -> Result<Option<RunId>> {
        self.ref_store.get_promotion(stage)
    }

    pub fn promotion_history(&self, stage: &str) -> Result<Vec<PromotionRecord>> {
        let path = self.history_path(stage);
        if !path.exists() {
            return Ok(vec![]);
        }
        let data = std::fs::read(&path)?;
        let history: Vec<PromotionRecord> = serde_json::from_slice(&data)?;
        Ok(history)
    }
}
