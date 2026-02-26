/// Integration tests for the full RunBuilder → Run pipeline.
///
/// Exercises: RunBuilder, step recording, timing aggregation, object store
/// storage, RunIndex append/list/filter, and branch ref writes.
use std::collections::BTreeMap;
use std::sync::Arc;
use tempfile::tempdir;

use pearity_core::{
    LocalStore, RunBuilder, RunIndex, Store,
    run::{ResolvedInputs, RunConfig},
    step::{StepType, TokenUsage},
    index::RunIndexEntry,
    RunStatus,
};

fn make_store(dir: &tempfile::TempDir) -> Arc<dyn Store> {
    Arc::new(LocalStore::new(dir.path()))
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn inputs(query: &str) -> ResolvedInputs {
    let mut m = BTreeMap::new();
    m.insert("query".to_string(), serde_json::json!(query));
    ResolvedInputs(m)
}

fn config(name: &str) -> RunConfig {
    RunConfig {
        name: name.to_string(),
        preset: None,
        extra: BTreeMap::new(),
    }
}

fn usage(prompt: u64, completion: u64, cost_usd: f64) -> TokenUsage {
    TokenUsage {
        prompt_tokens: prompt,
        completion_tokens: completion,
        total_tokens: prompt + completion,
        cost_estimate_usd: Some(cost_usd),
    }
}

fn model_req() -> &'static [u8] {
    br#"{"messages":[{"role":"user","content":"summarize this document"}]}"#
}

fn model_resp() -> &'static [u8] {
    br#"{"content":"Here is a concise summary of the document."}"#
}

// ── Tests ─────────────────────────────────────────────────────────────────────

/// Build a run with all three step types, verify the resulting Run fields.
#[test]
fn test_run_builder_all_step_types() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    let mut b = RunBuilder::new(Arc::clone(&store), inputs("summarize this document"), config("test-agent"));
    b.set_branch("main");

    // 1. Model call
    b.enter_step("generate_summary", StepType::ModelCall);
    b.record_model_call(
        "fast", "openai", "gpt-4o-mini", "fp-abc",
        model_req(), model_resp(),
        usage(120, 80, 0.00003),
    ).unwrap();
    b.exit_step();

    // 2. Tool call
    b.enter_step("web_search", StepType::ToolCall);
    b.record_tool_call(
        "search", "schema-v1",
        br#"{"query":"latest news"}"#,
        br#"{"results":[{"title":"News item"}]}"#,
        340,
    ).unwrap();
    b.exit_step();

    // 3. Computation
    b.enter_step("post_process", StepType::Computation);
    b.record_computation(
        "format output",
        br#"{"raw":"Hello."}"#,
        br#"{"formatted":"Hello."}"#,
    ).unwrap();
    b.exit_step();

    let run = b.finalize().unwrap();

    assert!(!run.id.as_str().is_empty(), "run ID must be non-empty");
    assert_eq!(run.steps.len(), 3, "expected 3 top-level steps");
    assert_eq!(run.branch.as_deref(), Some("main"));
    assert!(run.content_hashes.len() >= 3, "content_hashes must cover all steps");

    let timing = run.timing.as_ref().expect("timing should be present");
    assert_eq!(timing.prompt_tokens, 120);
    assert_eq!(timing.completion_tokens, 80);
    assert_eq!(timing.total_tokens, 200);
    let cost = timing.cost_estimate_usd.expect("cost should be set");
    assert!((cost - 0.00003).abs() < 1e-9, "cost should be ~0.00003");
}

/// Verify that step IDs are distinct for steps with different names/content.
#[test]
fn test_step_ids_are_distinct() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    let mut b = RunBuilder::new(Arc::clone(&store), inputs("q1"), config("agent"));

    b.enter_step("step_a", StepType::Computation);
    b.record_computation("step_a", br#"{"in":1}"#, br#"{"out":2}"#).unwrap();
    b.exit_step();

    b.enter_step("step_b", StepType::Computation);
    b.record_computation("step_b", br#"{"in":3}"#, br#"{"out":4}"#).unwrap();
    b.exit_step();

    let run = b.finalize().unwrap();

    assert_eq!(run.steps.len(), 2);
    assert_ne!(run.steps[0], run.steps[1], "different steps must have different IDs");
}

/// Verify token aggregation across multiple model calls.
#[test]
fn test_timing_aggregation_multiple_model_calls() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    let mut b = RunBuilder::new(Arc::clone(&store), inputs("multi"), config("multi-model"));

    for (prompt, completion, cost) in [(100u64, 50u64, 0.0001), (200, 100, 0.0002), (150, 75, 0.00015)] {
        b.enter_step("call", StepType::ModelCall);
        b.record_model_call(
            "fast", "openai", "gpt-4o-mini", "fp",
            model_req(), model_resp(),
            usage(prompt, completion, cost),
        ).unwrap();
        b.exit_step();
    }

    let run = b.finalize().unwrap();
    let t = run.timing.as_ref().unwrap();

    assert_eq!(t.prompt_tokens, 450);
    assert_eq!(t.completion_tokens, 225);
    assert_eq!(t.total_tokens, 675);
    let total_cost = t.cost_estimate_usd.unwrap();
    assert!((total_cost - 0.00045).abs() < 1e-9);
}

/// Run with no steps should still finalize cleanly.
#[test]
fn test_empty_run() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    let b = RunBuilder::new(Arc::clone(&store), inputs("empty"), config("noop"));
    let run = b.finalize().unwrap();

    assert!(run.steps.is_empty());
    let t = run.timing.as_ref().unwrap();
    assert_eq!(t.total_tokens, 0);
    assert!(t.cost_estimate_usd.is_none());
}

/// Two runs with different inputs must produce different run IDs.
#[test]
fn test_different_inputs_produce_different_run_ids() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    let b1 = RunBuilder::new(Arc::clone(&store), inputs("query one"), config("agent"));
    let run1 = b1.finalize().unwrap();

    let b2 = RunBuilder::new(Arc::clone(&store), inputs("query two"), config("agent"));
    let run2 = b2.finalize().unwrap();

    assert_ne!(run1.id, run2.id, "different inputs must produce different run IDs");
}

/// RunIndex: append entries, list_all, filter_by_branch, filter_by_tag, last_n.
#[test]
fn test_run_index_operations() {
    let dir = tempdir().unwrap();
    let index = RunIndex::new(dir.path());

    let make_entry = |id: &str, branch: &str, tags: Vec<&str>, tokens: u64| RunIndexEntry {
        id: pearity_core::ContentHash(id.to_string()),
        created_at: chrono::Utc::now(),
        branch: Some(branch.to_string()),
        tags: tags.into_iter().map(String::from).collect(),
        status: RunStatus::Complete,
        step_count: 3,
        total_tokens: tokens,
        cost_estimate_usd: None,
    };

    // Append several entries across two branches
    index.append(&make_entry("aaa", "main", vec![], 100)).unwrap();
    index.append(&make_entry("bbb", "main", vec!["v1.0"], 200)).unwrap();
    index.append(&make_entry("ccc", "experiment", vec![], 300)).unwrap();
    index.append(&make_entry("ddd", "experiment", vec!["v1.0"], 400)).unwrap();
    index.append(&make_entry("eee", "main", vec![], 500)).unwrap();

    // list_all
    let all = index.list_all().unwrap();
    assert_eq!(all.len(), 5);

    // filter_by_branch
    let main_runs = index.filter_by_branch("main").unwrap();
    assert_eq!(main_runs.len(), 3);
    assert!(main_runs.iter().all(|e| e.branch.as_deref() == Some("main")));

    let exp_runs = index.filter_by_branch("experiment").unwrap();
    assert_eq!(exp_runs.len(), 2);

    // filter_by_tag
    let tagged = index.filter_by_tag("v1.0").unwrap();
    assert_eq!(tagged.len(), 2);
    assert!(tagged.iter().all(|e| e.tags.contains(&"v1.0".to_string())));

    // last_n
    let last2 = index.last_n(2).unwrap();
    assert_eq!(last2.len(), 2);
    assert_eq!(last2[0].id.as_str(), "ddd");
    assert_eq!(last2[1].id.as_str(), "eee");

    // last_n larger than total
    let last10 = index.last_n(10).unwrap();
    assert_eq!(last10.len(), 5);
}

/// Large blob (> 4 KB) gets stored in the object store.
#[test]
fn test_large_blob_stored_in_objects() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);

    // Build a large response (> 4096 bytes)
    let large_response = format!(r#"{{"content": "{}"}}"#, "x".repeat(5000));
    let large_response_bytes = large_response.as_bytes();

    let mut b = RunBuilder::new(Arc::clone(&store), inputs("large"), config("agent"));
    b.enter_step("big_call", StepType::ModelCall);
    b.record_model_call(
        "strong", "anthropic", "claude-3-5-sonnet", "fp-xyz",
        model_req(),
        large_response_bytes,
        usage(100, 2000, 0.01),
    ).unwrap();
    b.exit_step();

    let run = b.finalize().unwrap();
    assert_eq!(run.steps.len(), 1);

    // The object store should have blobs (including the large response)
    let objects = store.as_ref().list(None).unwrap();
    assert!(!objects.is_empty(), "large blobs should be stored in the object store");
}
