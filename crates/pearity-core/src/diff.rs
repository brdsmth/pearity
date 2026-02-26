use similar::{TextDiff as SimTextDiff, ChangeTag};
use crate::run::{Run, RunId};
use crate::hash::ContentHash;

pub type StepId = ContentHash;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TextDiffResult {
    pub hunks: Vec<DiffHunk>,
    pub changed: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiffHunk {
    pub ops: Vec<DiffOp>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiffOp {
    pub kind: DiffOpKind,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffOpKind {
    Added,
    Removed,
    Equal,
}

pub fn text_diff(a: &str, b: &str) -> TextDiffResult {
    let diff = SimTextDiff::from_lines(a, b);
    let mut changed = false;

    // Build hunks from grouped operations
    let mut hunks = Vec::new();
    for group in diff.grouped_ops(3) {
        let mut ops = Vec::new();
        for op in &group {
            for change in diff.iter_changes(op) {
                let kind = match change.tag() {
                    ChangeTag::Insert => {
                        changed = true;
                        DiffOpKind::Added
                    }
                    ChangeTag::Delete => {
                        changed = true;
                        DiffOpKind::Removed
                    }
                    ChangeTag::Equal => DiffOpKind::Equal,
                };
                let content = change.value().to_string();
                ops.push(DiffOp { kind, content });
            }
        }
        if !ops.is_empty() {
            hunks.push(DiffHunk { ops });
        }
    }

    TextDiffResult { hunks, changed }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JsonDiffResult {
    pub ops: Vec<JsonPatchOp>,
    pub changed: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JsonPatchOp {
    pub op: JsonPatchOpKind,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JsonPatchOpKind {
    Add,
    Remove,
    Replace,
}

pub fn json_diff(a: &serde_json::Value, b: &serde_json::Value) -> JsonDiffResult {
    let mut ops = Vec::new();
    diff_values(a, b, "", &mut ops);
    let changed = !ops.is_empty();
    JsonDiffResult { ops, changed }
}

fn diff_values(
    a: &serde_json::Value,
    b: &serde_json::Value,
    path: &str,
    ops: &mut Vec<JsonPatchOp>,
) {
    use serde_json::Value;

    match (a, b) {
        (Value::Object(map_a), Value::Object(map_b)) => {
            // Keys in a but not in b -> Remove
            for key in map_a.keys() {
                if !map_b.contains_key(key) {
                    ops.push(JsonPatchOp {
                        op: JsonPatchOpKind::Remove,
                        path: format!("{}/{}", path, key),
                        value: None,
                        old_value: Some(map_a[key].clone()),
                    });
                }
            }
            // Keys in b but not in a -> Add
            for key in map_b.keys() {
                if !map_a.contains_key(key) {
                    ops.push(JsonPatchOp {
                        op: JsonPatchOpKind::Add,
                        path: format!("{}/{}", path, key),
                        value: Some(map_b[key].clone()),
                        old_value: None,
                    });
                }
            }
            // Keys in both -> recurse
            for key in map_a.keys() {
                if let Some(val_b) = map_b.get(key) {
                    diff_values(&map_a[key], val_b, &format!("{}/{}", path, key), ops);
                }
            }
        }
        (Value::Array(arr_a), Value::Array(arr_b)) => {
            let len = arr_a.len().max(arr_b.len());
            for i in 0..len {
                let item_path = format!("{}/{}", path, i);
                match (arr_a.get(i), arr_b.get(i)) {
                    (Some(va), Some(vb)) => diff_values(va, vb, &item_path, ops),
                    (Some(va), None) => {
                        ops.push(JsonPatchOp {
                            op: JsonPatchOpKind::Remove,
                            path: item_path,
                            value: None,
                            old_value: Some(va.clone()),
                        });
                    }
                    (None, Some(vb)) => {
                        ops.push(JsonPatchOp {
                            op: JsonPatchOpKind::Add,
                            path: item_path,
                            value: Some(vb.clone()),
                            old_value: None,
                        });
                    }
                    (None, None) => {}
                }
            }
        }
        _ => {
            if a != b {
                ops.push(JsonPatchOp {
                    op: JsonPatchOpKind::Replace,
                    path: path.to_string(),
                    value: Some(b.clone()),
                    old_value: Some(a.clone()),
                });
            }
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RunDiff {
    pub run_a: RunId,
    pub run_b: RunId,
    pub input_diff: JsonDiffResult,
    pub config_diff: JsonDiffResult,
    pub step_diffs: Vec<StepDiff>,
    pub summary: DiffSummary,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StepDiff {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_a: Option<StepId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_b: Option<StepId>,
    pub diff_type: StepDiffType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_diff: Option<ModelDiff>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_diff: Option<ToolDiff>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepDiffType {
    Added,
    Removed,
    Modified,
    Unchanged,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModelDiff {
    pub request_diff: Option<TextDiffResult>,
    pub response_diff: Option<TextDiffResult>,
    pub token_delta: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolDiff {
    pub tool_name_changed: bool,
    pub request_diff: Option<TextDiffResult>,
    pub response_diff: Option<TextDiffResult>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiffSummary {
    pub steps_added: usize,
    pub steps_removed: usize,
    pub steps_modified: usize,
    pub steps_unchanged: usize,
    pub total_token_delta: i64,
    pub description: String,
}

pub fn diff_runs(run_a: &Run, run_b: &Run) -> RunDiff {
    let input_a = serde_json::to_value(&run_a.inputs).unwrap_or(serde_json::Value::Null);
    let input_b = serde_json::to_value(&run_b.inputs).unwrap_or(serde_json::Value::Null);
    let input_diff = json_diff(&input_a, &input_b);

    let config_a = serde_json::to_value(&run_a.config).unwrap_or(serde_json::Value::Null);
    let config_b = serde_json::to_value(&run_b.config).unwrap_or(serde_json::Value::Null);
    let config_diff = json_diff(&config_a, &config_b);

    // Compare steps by position
    let steps_a = &run_a.steps;
    let steps_b = &run_b.steps;
    let max_len = steps_a.len().max(steps_b.len());

    let mut step_diffs = Vec::new();
    let mut steps_added = 0usize;
    let mut steps_removed = 0usize;
    let mut steps_modified = 0usize;
    let mut steps_unchanged = 0usize;
    let mut total_token_delta: i64 = 0;

    for i in 0..max_len {
        let sa = steps_a.get(i);
        let sb = steps_b.get(i);

        match (sa, sb) {
            (Some(a), Some(b)) => {
                if a == b {
                    steps_unchanged += 1;
                    step_diffs.push(StepDiff {
                        step_a: Some(a.clone()),
                        step_b: Some(b.clone()),
                        diff_type: StepDiffType::Unchanged,
                        model_diff: None,
                        tool_diff: None,
                    });
                } else {
                    steps_modified += 1;
                    step_diffs.push(StepDiff {
                        step_a: Some(a.clone()),
                        step_b: Some(b.clone()),
                        diff_type: StepDiffType::Modified,
                        model_diff: None,
                        tool_diff: None,
                    });
                }
            }
            (Some(a), None) => {
                steps_removed += 1;
                step_diffs.push(StepDiff {
                    step_a: Some(a.clone()),
                    step_b: None,
                    diff_type: StepDiffType::Removed,
                    model_diff: None,
                    tool_diff: None,
                });
            }
            (None, Some(b)) => {
                steps_added += 1;
                step_diffs.push(StepDiff {
                    step_a: None,
                    step_b: Some(b.clone()),
                    diff_type: StepDiffType::Added,
                    model_diff: None,
                    tool_diff: None,
                });
            }
            (None, None) => {}
        }
    }

    // Token delta from timing metadata
    if let (Some(ta), Some(tb)) = (&run_a.timing, &run_b.timing) {
        total_token_delta = tb.total_tokens as i64 - ta.total_tokens as i64;
    }

    let description = format!(
        "Runs differ: {} step(s) added, {} removed, {} modified, {} unchanged. Token delta: {}.",
        steps_added, steps_removed, steps_modified, steps_unchanged, total_token_delta
    );

    let summary = DiffSummary {
        steps_added,
        steps_removed,
        steps_modified,
        steps_unchanged,
        total_token_delta,
        description,
    };

    RunDiff {
        run_a: run_a.id.clone(),
        run_b: run_b.id.clone(),
        input_diff,
        config_diff,
        step_diffs,
        summary,
    }
}
