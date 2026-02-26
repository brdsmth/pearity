use std::collections::BTreeMap;
use std::sync::Arc;
use chrono::Utc;
use crate::{
    store::{Store, put_json_dyn},
    run::{Run, RunConfig, ResolvedInputs, RunStatus, TimingMetadata},
    step::{Step, StepType, ModelCallData, ToolCallData, ComputationData, TokenUsage},
    hash::ContentHash,
    Result,
};

const LARGE_BLOB_THRESHOLD: usize = 4096;

pub struct RunBuilder {
    store: Arc<dyn Store>,
    inputs: ResolvedInputs,
    config: RunConfig,
    branch: Option<String>,
    capability_scope: Vec<String>,
    steps: Vec<Step>,
    step_stack: Vec<usize>, // indices into `steps` — current nesting path
    created_at: chrono::DateTime<Utc>,
}

impl RunBuilder {
    pub fn new(store: Arc<dyn Store>, inputs: ResolvedInputs, config: RunConfig) -> Self {
        Self {
            store,
            inputs,
            config,
            branch: None,
            capability_scope: vec![],
            steps: vec![],
            step_stack: vec![],
            created_at: Utc::now(),
        }
    }

    pub fn set_branch(&mut self, branch: impl Into<String>) {
        self.branch = Some(branch.into());
    }

    pub fn set_inputs(&mut self, inputs: ResolvedInputs) {
        self.inputs = inputs;
    }

    pub fn set_config(&mut self, config: RunConfig) {
        self.config = config;
    }

    pub fn set_capability_scope(&mut self, scope: Vec<String>) {
        self.capability_scope = scope;
    }

    /// Enter a new step scope. Returns the index of the newly created step.
    pub fn enter_step(&mut self, name: &str, step_type: StepType) -> usize {
        let parent_step_id = self.step_stack.last().and_then(|&idx| {
            self.steps.get(idx).map(|s| s.id.clone())
        });

        // Placeholder id; will be recomputed in finalize
        let placeholder_id = ContentHash(format!("placeholder_{}", self.steps.len()));
        let placeholder_hash = placeholder_id.clone();

        let step = Step {
            id: placeholder_id,
            parent_step_id,
            step_type,
            name: name.to_string(),
            started_at: Utc::now(),
            ended_at: Utc::now(),
            model_call: None,
            tool_call: None,
            computation: None,
            children: vec![],
            content_hash: placeholder_hash,
        };

        let idx = self.steps.len();
        self.steps.push(step);
        self.step_stack.push(idx);
        idx
    }

    /// Exit the current step scope, recording the end time.
    pub fn exit_step(&mut self) {
        if let Some(idx) = self.step_stack.pop() {
            self.steps[idx].ended_at = Utc::now();

            // Register this step as a child of the parent
            if let Some(&parent_idx) = self.step_stack.last() {
                let child_id = self.steps[idx].id.clone();
                self.steps[parent_idx].children.push(child_id);
            }
        }
    }

    /// Store a blob: if small, compute hash only; if large, store in object store and return hash.
    fn store_blob(&self, data: &[u8]) -> Result<ContentHash> {
        let hash = ContentHash::of_bytes(data);
        if data.len() > LARGE_BLOB_THRESHOLD {
            self.store.put(data)?;
        }
        Ok(hash)
    }

    /// Record a model call on the current top-of-stack step.
    pub fn record_model_call(
        &mut self,
        preset: impl Into<String>,
        provider: impl Into<String>,
        model_id: impl Into<String>,
        fingerprint: impl Into<String>,
        request: &[u8],
        response: &[u8],
        usage: TokenUsage,
    ) -> Result<()> {
        let request_hash = self.store_blob(request)?;
        let response_hash = self.store_blob(response)?;

        let data = ModelCallData {
            preset: preset.into(),
            request_hash,
            response_hash,
            provider: provider.into(),
            model_id: model_id.into(),
            fingerprint: fingerprint.into(),
            usage,
        };

        if let Some(&idx) = self.step_stack.last() {
            self.steps[idx].model_call = Some(data);
        }
        Ok(())
    }

    /// Record a tool call on the current top-of-stack step.
    pub fn record_tool_call(
        &mut self,
        tool_name: impl Into<String>,
        tool_schema_hash: impl Into<String>,
        request: &[u8],
        response: &[u8],
        duration_ms: u64,
    ) -> Result<()> {
        let request_hash = self.store_blob(request)?;
        let response_hash = self.store_blob(response)?;

        let data = ToolCallData {
            tool_name: tool_name.into(),
            tool_schema_hash: tool_schema_hash.into(),
            request_hash,
            response_hash,
            duration_ms,
        };

        if let Some(&idx) = self.step_stack.last() {
            self.steps[idx].tool_call = Some(data);
        }
        Ok(())
    }

    /// Record a computation on the current top-of-stack step.
    pub fn record_computation(
        &mut self,
        description: impl Into<String>,
        input: &[u8],
        output: &[u8],
    ) -> Result<()> {
        let input_hash = self.store_blob(input)?;
        let output_hash = self.store_blob(output)?;

        let data = ComputationData {
            description: description.into(),
            input_hash,
            output_hash,
        };

        if let Some(&idx) = self.step_stack.last() {
            self.steps[idx].computation = Some(data);
        }
        Ok(())
    }

    /// Finalize the builder into an immutable Run.
    pub fn finalize(mut self) -> Result<Run> {
        // Close any unclosed steps
        while !self.step_stack.is_empty() {
            self.exit_step();
        }

        // Compute content hashes for all steps
        // We iterate over indices so we can update in place
        for i in 0..self.steps.len() {
            // Build a canonical representation for hashing
            // We use the step fields (excluding id and content_hash, which are derived)
            #[derive(serde::Serialize)]
            struct StepContent<'a> {
                parent_step_id: &'a Option<crate::run::StepId>,
                step_type: &'a StepType,
                name: &'a str,
                started_at: &'a chrono::DateTime<Utc>,
                ended_at: &'a chrono::DateTime<Utc>,
                model_call: &'a Option<ModelCallData>,
                tool_call: &'a Option<ToolCallData>,
                computation: &'a Option<ComputationData>,
                children: &'a Vec<crate::run::StepId>,
            }

            let content = StepContent {
                parent_step_id: &self.steps[i].parent_step_id,
                step_type: &self.steps[i].step_type,
                name: &self.steps[i].name,
                started_at: &self.steps[i].started_at,
                ended_at: &self.steps[i].ended_at,
                model_call: &self.steps[i].model_call,
                tool_call: &self.steps[i].tool_call,
                computation: &self.steps[i].computation,
                children: &self.steps[i].children,
            };

            let content_hash = ContentHash::of_json(&content)?;
            self.steps[i].content_hash = content_hash.clone();
            self.steps[i].id = content_hash;
        }

        // Update children IDs after step IDs are finalized
        for i in 0..self.steps.len() {
            // Re-assign parent_step_id based on actual final IDs
            // We need to rebuild children lists using final IDs
            // First, clear children lists since they were built with placeholder IDs
            self.steps[i].children = vec![];
        }

        // Rebuild children lists with final IDs
        // We need to track which step is parent of which
        let step_ids: Vec<ContentHash> = self.steps.iter().map(|s| s.id.clone()).collect();

        // Rebuild parent-child relationships
        // For each step that has a parent_step_id, find its parent and add to children
        // But parent_step_id was set with placeholder IDs. We need to re-map.
        // Instead, reconstruct parent relationships by index.
        // We'll do a second pass using the original step_stack logic we tracked.

        // Since we already built the parent-step-index relationships at enter_step/exit_step
        // time (stored via parent_step_id which used placeholder IDs), we need to map
        // placeholder IDs back to indices and then use final IDs.

        // Build a map from placeholder to index: placeholder_N -> N
        // Actually we stored parent_step_id as the id of the parent step at enter_step time.
        // At that time steps had placeholder ids "placeholder_N". So we can parse these.
        let mut parent_map: Vec<Option<usize>> = vec![None; self.steps.len()];
        for (i, step) in self.steps.iter().enumerate() {
            if let Some(ref parent_id) = step.parent_step_id {
                // Parse "placeholder_N"
                if let Some(idx_str) = parent_id.0.strip_prefix("placeholder_") {
                    if let Ok(parent_idx) = idx_str.parse::<usize>() {
                        parent_map[i] = Some(parent_idx);
                    }
                } else {
                    // Parent id is already a real hash (shouldn't happen in new builds,
                    // but handle gracefully)
                }
            }
        }

        // Now rebuild children using final IDs
        for (i, maybe_parent) in parent_map.iter().enumerate() {
            if let Some(parent_idx) = maybe_parent {
                let child_id = step_ids[i].clone();
                self.steps[*parent_idx].children.push(child_id);
            }
        }

        // Fix parent_step_id to use real IDs
        for (i, step) in self.steps.iter_mut().enumerate() {
            if let Some(parent_idx) = parent_map[i] {
                step.parent_step_id = Some(step_ids[parent_idx].clone());
            } else {
                step.parent_step_id = None;
            }
        }

        // Compute aggregated timing metadata
        let total_tokens: u64 = self.steps.iter().filter_map(|s| {
            s.model_call.as_ref().map(|m| m.usage.total_tokens)
        }).sum();
        let prompt_tokens: u64 = self.steps.iter().filter_map(|s| {
            s.model_call.as_ref().map(|m| m.usage.prompt_tokens)
        }).sum();
        let completion_tokens: u64 = self.steps.iter().filter_map(|s| {
            s.model_call.as_ref().map(|m| m.usage.completion_tokens)
        }).sum();
        let cost_estimate_usd: Option<f64> = {
            let costs: Vec<f64> = self.steps.iter().filter_map(|s| {
                s.model_call.as_ref().and_then(|m| m.usage.cost_estimate_usd)
            }).collect();
            if costs.is_empty() { None } else { Some(costs.iter().sum()) }
        };

        let top_level_step_ids: Vec<crate::run::StepId> = self
            .steps
            .iter()
            .enumerate()
            .filter(|(i, _)| parent_map[*i].is_none())
            .map(|(_, s)| s.id.clone())
            .collect();

        // Compute run ID: hash of (inputs, config, top-level step IDs)
        let run_id = ContentHash::of_json(&(
            &self.inputs,
            &self.config,
            &top_level_step_ids,
        ))?;

        // Compute content_hashes map for the run manifest
        let mut content_hashes: BTreeMap<String, String> = BTreeMap::new();
        for step in &self.steps {
            content_hashes.insert(step.id.as_str().to_string(), step.content_hash.as_str().to_string());
        }

        // Determine run status
        let status = RunStatus::Complete;

        let timing = TimingMetadata {
            wall_ms: 0, // Could be set by caller
            prompt_tokens,
            completion_tokens,
            total_tokens,
            cost_estimate_usd,
        };

        let run = Run {
            id: run_id,
            parent_id: None,
            created_at: self.created_at,
            inputs: self.inputs,
            config: self.config,
            steps: top_level_step_ids,
            provider_fingerprint: None,
            parameter_config: None,
            tool_schema_hash: None,
            capability_scope: self.capability_scope,
            timing: Some(timing),
            content_hashes,
            tags: vec![],
            branch: self.branch,
            promoted_to: None,
            status,
        };

        // Store all steps in the object store
        for step in &self.steps {
            put_json_dyn(self.store.as_ref(), step)?;
        }

        // Store the run manifest
        put_json_dyn(self.store.as_ref(), &run)?;

        Ok(run)
    }
}
