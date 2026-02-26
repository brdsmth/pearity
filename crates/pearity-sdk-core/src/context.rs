use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::collections::BTreeMap;
use pearity_core::{
    RunBuilder, ResolvedInputs, RunConfig, TokenUsage,
    LocalStore, RunIndex, RunIndexEntry, RefStore,
};

pub struct SdkRunContext {
    pearity_dir: PathBuf,
    pub builder: RunBuilder,
    branch: Option<String>,
}

impl SdkRunContext {
    /// Initialize from the current working directory (looks for .pearity/)
    pub fn from_cwd() -> anyhow::Result<Self> {
        let cwd = std::env::current_dir()?;
        Self::from_dir(&cwd)
    }

    pub fn from_dir(dir: &Path) -> anyhow::Result<Self> {
        let pearity_dir = dir.join(".pearity");
        if !pearity_dir.exists() {
            anyhow::bail!(
                "No .pearity directory found in {:?}. Run `pearity init` first.",
                dir
            );
        }
        let store = Arc::new(LocalStore::new(&pearity_dir));
        let inputs = ResolvedInputs(BTreeMap::new());
        let config = RunConfig {
            name: "sdk-run".to_string(),
            preset: None,
            extra: BTreeMap::new(),
        };
        let builder = RunBuilder::new(store, inputs, config);
        Ok(Self {
            pearity_dir,
            builder,
            branch: Some("main".to_string()),
        })
    }

    pub fn with_inputs(mut self, inputs: serde_json::Value) -> anyhow::Result<Self> {
        if let serde_json::Value::Object(map) = inputs {
            let btree: BTreeMap<String, serde_json::Value> = map.into_iter().collect();
            self.builder.set_inputs(ResolvedInputs(btree));
        }
        Ok(self)
    }

    pub fn with_config(mut self, config: serde_json::Value) -> anyhow::Result<Self> {
        if let serde_json::Value::Object(map) = config {
            let name = map
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("sdk-run")
                .to_string();
            let preset = map
                .get("preset")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let extra: BTreeMap<String, serde_json::Value> = map
                .into_iter()
                .filter(|(k, _)| k != "name" && k != "preset")
                .collect();
            self.builder.set_config(RunConfig { name, preset, extra });
        }
        Ok(self)
    }

    pub fn set_branch(&mut self, branch: impl Into<String>) {
        let b = branch.into();
        self.builder.set_branch(b.clone());
        self.branch = Some(b);
    }

    /// Record a model call step. request and response are JSON values.
    pub fn record_model_call(
        &mut self,
        preset: &str,
        request: serde_json::Value,
        response: serde_json::Value,
        provider: &str,
        model_id: &str,
        fingerprint: &str,
        prompt_tokens: u64,
        completion_tokens: u64,
    ) -> anyhow::Result<String> {
        let usage = TokenUsage {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens + completion_tokens,
            cost_estimate_usd: None,
        };
        let request_bytes = serde_json::to_vec(&request)?;
        let response_bytes = serde_json::to_vec(&response)?;

        // Enter a step scope, record the model call, then exit
        self.builder.enter_step("model_call", pearity_core::StepType::ModelCall);
        self.builder.record_model_call(
            preset,
            provider,
            model_id,
            fingerprint,
            &request_bytes,
            &response_bytes,
            usage,
        )?;
        self.builder.exit_step();

        // Return a synthetic step id (the step id will be finalized during finalize())
        // We return the hash of the request bytes as a proxy identifier
        let hash = pearity_core::ContentHash::of_bytes(&request_bytes);
        Ok(hash.as_str().to_string())
    }

    /// Record a tool call step.
    pub fn record_tool_call(
        &mut self,
        name: &str,
        request: serde_json::Value,
        response: serde_json::Value,
        duration_ms: u64,
    ) -> anyhow::Result<String> {
        let request_bytes = serde_json::to_vec(&request)?;
        let response_bytes = serde_json::to_vec(&response)?;

        self.builder.enter_step("tool_call", pearity_core::StepType::ToolCall);
        self.builder.record_tool_call(
            name,
            "",
            &request_bytes,
            &response_bytes,
            duration_ms,
        )?;
        self.builder.exit_step();

        let hash = pearity_core::ContentHash::of_bytes(&request_bytes);
        Ok(hash.as_str().to_string())
    }

    /// Record a computation step.
    pub fn record_computation(
        &mut self,
        description: &str,
        input: serde_json::Value,
        output: serde_json::Value,
    ) -> anyhow::Result<String> {
        let input_bytes = serde_json::to_vec(&input)?;
        let output_bytes = serde_json::to_vec(&output)?;

        self.builder
            .enter_step("computation", pearity_core::StepType::Computation);
        self.builder
            .record_computation(description, &input_bytes, &output_bytes)?;
        self.builder.exit_step();

        let hash = pearity_core::ContentHash::of_bytes(&input_bytes);
        Ok(hash.as_str().to_string())
    }

    /// Finalize the run. Returns the run as JSON.
    pub fn finalize(self) -> anyhow::Result<serde_json::Value> {
        let pearity_dir = self.pearity_dir.clone();
        let run = self.builder.finalize()?;

        // Write run manifest
        let run_path = pearity_dir
            .join("runs")
            .join(format!("{}.json", run.id.as_str()));
        std::fs::create_dir_all(run_path.parent().unwrap())?;
        std::fs::write(&run_path, serde_json::to_vec_pretty(&run)?)?;

        // Update index
        let index = RunIndex::new(&pearity_dir);
        let (total_tokens, cost_estimate_usd) = run
            .timing
            .as_ref()
            .map(|t| (t.total_tokens, t.cost_estimate_usd))
            .unwrap_or((0, None));
        let entry = RunIndexEntry {
            id: run.id.clone(),
            created_at: run.created_at,
            branch: run.branch.clone(),
            tags: run.tags.clone(),
            status: run.status.clone(),
            step_count: run.steps.len(),
            total_tokens,
            cost_estimate_usd,
        };
        index.append(&entry)?;

        // Update branch ref
        if let Some(ref branch) = run.branch {
            let refs = RefStore::new(&pearity_dir);
            refs.set_branch(branch, &run.id)?;
        }

        Ok(serde_json::to_value(&run)?)
    }
}

// Also provide SdkRunBuilder as a simpler name alias
pub type SdkRunBuilder = SdkRunContext;
