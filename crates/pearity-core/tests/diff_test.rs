/// Tests for the diff engine: text_diff, json_diff, and diff_runs.
use std::collections::BTreeMap;
use std::sync::Arc;
use tempfile::tempdir;

use pearity_core::{
    LocalStore, RunBuilder, Store,
    run::{ResolvedInputs, RunConfig},
    step::{StepType, TokenUsage},
    diff::{self, DiffOpKind, StepDiffType},
};

fn make_store(dir: &tempfile::TempDir) -> Arc<dyn Store> {
    Arc::new(LocalStore::new(dir.path()))
}

fn inputs(query: &str) -> ResolvedInputs {
    let mut m = BTreeMap::new();
    m.insert("query".to_string(), serde_json::json!(query));
    ResolvedInputs(m)
}

fn config(name: &str) -> RunConfig {
    RunConfig { name: name.to_string(), preset: None, extra: BTreeMap::new() }
}

fn usage(prompt: u64, completion: u64) -> TokenUsage {
    TokenUsage {
        prompt_tokens: prompt,
        completion_tokens: completion,
        total_tokens: prompt + completion,
        cost_estimate_usd: None,
    }
}

fn build_single_model_run(query: &str, model: &str, tokens: (u64, u64)) -> pearity_core::Run {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);
    let mut b = RunBuilder::new(Arc::clone(&store), inputs(query), config("agent"));
    b.enter_step("generate", StepType::ModelCall);
    b.record_model_call(
        "fast", "openai", model, "fp",
        br#"{"messages":[{"role":"user","content":"hello"}]}"#,
        br#"{"content":"world"}"#,
        usage(tokens.0, tokens.1),
    ).unwrap();
    b.exit_step();
    b.finalize().unwrap()
}

// ── text_diff ─────────────────────────────────────────────────────────────────

#[test]
fn test_text_diff_identical() {
    let result = diff::text_diff("hello world\n", "hello world\n");
    assert!(!result.changed, "identical strings should produce no diff");
}

#[test]
fn test_text_diff_changed() {
    let a = "The quick brown fox\njumped over the lazy dog\n";
    let b = "The quick brown fox\nleaped over the lazy dog\n";
    let result = diff::text_diff(a, b);
    assert!(result.changed, "different strings should produce a diff");

    // Should contain both removed and added operations
    let all_ops: Vec<_> = result.hunks.iter().flat_map(|h| h.ops.iter()).collect();
    assert!(all_ops.iter().any(|o| matches!(o.kind, DiffOpKind::Removed)));
    assert!(all_ops.iter().any(|o| matches!(o.kind, DiffOpKind::Added)));
}

#[test]
fn test_text_diff_empty_strings() {
    let result = diff::text_diff("", "");
    assert!(!result.changed);
}

#[test]
fn test_text_diff_addition_only() {
    let result = diff::text_diff("", "new line\n");
    assert!(result.changed);
    let all_ops: Vec<_> = result.hunks.iter().flat_map(|h| h.ops.iter()).collect();
    assert!(all_ops.iter().any(|o| matches!(o.kind, DiffOpKind::Added)));
    assert!(!all_ops.iter().any(|o| matches!(o.kind, DiffOpKind::Removed)));
}

// ── json_diff ─────────────────────────────────────────────────────────────────

#[test]
fn test_json_diff_identical() {
    let a = serde_json::json!({"model": "gpt-4o", "temperature": 0.0});
    let result = diff::json_diff(&a, &a);
    assert!(!result.changed, "identical JSON should produce no diff");
    assert!(result.ops.is_empty());
}

#[test]
fn test_json_diff_model_changed() {
    let a = serde_json::json!({"model": "gpt-4o", "temperature": 0.0});
    let b = serde_json::json!({"model": "gpt-4o-turbo", "temperature": 0.0});
    let result = diff::json_diff(&a, &b);
    assert!(result.changed);
    assert_eq!(result.ops.len(), 1, "only model field changed");
    assert!(result.ops[0].path.contains("model"));
}

#[test]
fn test_json_diff_key_added() {
    let a = serde_json::json!({"model": "gpt-4o"});
    let b = serde_json::json!({"model": "gpt-4o", "max_tokens": 1000});
    let result = diff::json_diff(&a, &b);
    assert!(result.changed);
    assert!(result.ops.iter().any(|op| matches!(op.op, diff::JsonPatchOpKind::Add)));
}

#[test]
fn test_json_diff_key_removed() {
    let a = serde_json::json!({"model": "gpt-4o", "temperature": 0.5});
    let b = serde_json::json!({"model": "gpt-4o"});
    let result = diff::json_diff(&a, &b);
    assert!(result.changed);
    assert!(result.ops.iter().any(|op| matches!(op.op, diff::JsonPatchOpKind::Remove)));
}

// ── diff_runs ─────────────────────────────────────────────────────────────────

/// Diff a run against itself — all steps unchanged, zero delta.
#[test]
fn test_diff_run_with_itself() {
    let run = build_single_model_run("hello", "gpt-4o-mini", (100, 50));
    let result = diff::diff_runs(&run, &run);

    assert_eq!(result.summary.steps_added, 0);
    assert_eq!(result.summary.steps_removed, 0);
    assert_eq!(result.summary.steps_modified, 0);
    assert_eq!(result.summary.steps_unchanged, 1);
    assert_eq!(result.summary.total_token_delta, 0);
}

/// Diff two separately-built runs with the same logical content. Because the
/// Rust RunBuilder includes timestamps in step hashes, the step IDs differ
/// between runs even when the model call data is identical — they show as
/// "modified" rather than "unchanged". This test documents that behavior.
#[test]
fn test_diff_runs_independently_built() {
    let run_a = build_single_model_run("query alpha", "gpt-4o-mini", (100, 50));
    let run_b = build_single_model_run("query alpha", "gpt-4o-mini", (100, 50));

    let result = diff::diff_runs(&run_a, &run_b);

    // Steps differ (timestamps included in hash), inputs and config are the same
    assert_eq!(result.summary.steps_added + result.summary.steps_removed
               + result.summary.steps_modified + result.summary.steps_unchanged, 1,
               "total step count should be 1");
    assert_eq!(result.step_diffs.len(), 1);
    // Run IDs differ (step IDs differ, so run ID = hash(inputs, config, steps) differs)
    assert_ne!(run_a.id, run_b.id);
}

/// Diff two runs where run_b has more tokens — verify token delta.
#[test]
fn test_diff_runs_token_delta() {
    let run_a = build_single_model_run("hello", "gpt-4o-mini", (100, 50));
    let run_b = build_single_model_run("hello", "gpt-4o-mini", (200, 150));

    let result = diff::diff_runs(&run_a, &run_b);
    // run_b has 350 total tokens vs run_a's 150 → delta = +200
    assert_eq!(result.summary.total_token_delta, 200);
}

/// Diff run_a (1 step) vs run_b (0 steps) — step is "removed".
#[test]
fn test_diff_runs_step_removed() {
    let run_with_step = build_single_model_run("hello", "gpt-4o-mini", (100, 50));

    let dir = tempdir().unwrap();
    let store = make_store(&dir);
    let b = RunBuilder::new(Arc::clone(&store), inputs("hello"), config("agent"));
    let run_empty = b.finalize().unwrap();

    let result = diff::diff_runs(&run_with_step, &run_empty);
    assert_eq!(result.summary.steps_removed, 1);
    assert_eq!(result.summary.steps_added, 0);
    assert_eq!(result.step_diffs[0].diff_type, StepDiffType::Removed);
}

/// Diff run_a (0 steps) vs run_b (1 step) — step is "added".
#[test]
fn test_diff_runs_step_added() {
    let dir = tempdir().unwrap();
    let store = make_store(&dir);
    let b = RunBuilder::new(Arc::clone(&store), inputs("hello"), config("agent"));
    let run_empty = b.finalize().unwrap();

    let run_with_step = build_single_model_run("hello", "gpt-4o-mini", (100, 50));

    let result = diff::diff_runs(&run_empty, &run_with_step);
    assert_eq!(result.summary.steps_added, 1);
    assert_eq!(result.summary.steps_removed, 0);
    assert_eq!(result.step_diffs[0].diff_type, StepDiffType::Added);
}

/// Diff result carries correct run IDs.
#[test]
fn test_diff_result_run_ids() {
    let run_a = build_single_model_run("query a", "gpt-4o-mini", (10, 5));
    let run_b = build_single_model_run("query b", "gpt-4o-mini", (20, 10));

    let result = diff::diff_runs(&run_a, &run_b);
    assert_eq!(result.run_a, run_a.id);
    assert_eq!(result.run_b, run_b.id);
}
