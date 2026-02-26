use std::sync::Arc;
use chrono::Utc;
use crate::{
    store::{Store, put_json_dyn, get_json_dyn},
    refs::RefStore,
    run::{Run, RunId, RunConfig, ResolvedInputs, RunStatus},
    hash::ContentHash,
    error::{PearityError, Result},
};

#[derive(Debug, Clone)]
pub enum ReplayMode {
    Live,
    Frozen,
    Hybrid,
}

#[derive(Debug, Clone)]
pub struct ReplayConfig {
    pub mode: ReplayMode,
    pub source_run_id: RunId,
    pub re_execute_steps: Option<Vec<RunId>>,
    pub config_overrides: Option<RunConfig>,
    pub input_overrides: Option<ResolvedInputs>,
}

pub struct ReplayEngine {
    store: Arc<dyn Store>,
    ref_store: Arc<RefStore>,
}

impl ReplayEngine {
    pub fn new(store: Arc<dyn Store>, ref_store: Arc<RefStore>) -> Self {
        Self { store, ref_store }
    }

    /// Frozen replay: reconstruct a new Run from stored outputs (no external calls).
    /// The new run will have parent_id = source run's id.
    pub fn replay_frozen(&self, config: &ReplayConfig) -> Result<Run> {
        // Load the source run from store
        let source_run: Run = get_json_dyn(self.store.as_ref(), &config.source_run_id)?
            .ok_or_else(|| PearityError::RunNotFound {
                id: config.source_run_id.as_str().to_string(),
            })?;

        // Apply input overrides if provided
        let inputs = if let Some(ref overrides) = config.input_overrides {
            overrides.clone()
        } else {
            source_run.inputs.clone()
        };

        // Apply config overrides if provided
        let run_config = if let Some(ref overrides) = config.config_overrides {
            overrides.clone()
        } else {
            source_run.config.clone()
        };

        // Create a new Run with the same steps but a new ID and timestamp
        let new_created_at = Utc::now();

        // Compute new run ID with updated inputs/config and a nonce (timestamp)
        let new_id = ContentHash::of_json(&(
            &inputs,
            &run_config,
            &source_run.steps,
            new_created_at.timestamp_nanos_opt().unwrap_or(0),
        ))?;

        let new_run = Run {
            id: new_id,
            parent_id: Some(source_run.id.clone()),
            created_at: new_created_at,
            inputs,
            config: run_config,
            steps: source_run.steps.clone(),
            provider_fingerprint: source_run.provider_fingerprint.clone(),
            parameter_config: source_run.parameter_config.clone(),
            tool_schema_hash: source_run.tool_schema_hash.clone(),
            capability_scope: source_run.capability_scope.clone(),
            timing: source_run.timing.clone(),
            content_hashes: source_run.content_hashes.clone(),
            tags: source_run.tags.clone(),
            branch: source_run.branch.clone(),
            promoted_to: None,
            status: RunStatus::Complete,
        };

        // Store the new run manifest
        put_json_dyn(self.store.as_ref(), &new_run)?;

        Ok(new_run)
    }
}
