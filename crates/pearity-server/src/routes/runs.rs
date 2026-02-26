use axum::{extract::{Path, Query, State}, response::{IntoResponse, Response}};
use serde::Deserialize;
use std::fs;
use crate::{response::{ok, ok_paged, not_found, internal_error}, state::AppState};
use pearity_core::{Run, RunIndexEntry};

#[derive(Deserialize)]
pub struct ListRunsQuery {
    pub branch: Option<String>,
    pub tag: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub sort: Option<String>,
}

pub async fn list_runs(State(state): State<AppState>, Query(q): Query<ListRunsQuery>) -> Response {
    let limit = q.limit.unwrap_or(50);
    let offset = q.offset.unwrap_or(0);

    let mut runs = match state.index.list_all() {
        Ok(r) => r,
        Err(e) => return internal_error(&e.to_string()),
    };

    // Filter
    if let Some(branch) = &q.branch {
        runs.retain(|r| r.branch.as_deref() == Some(branch.as_str()));
    }
    if let Some(tag) = &q.tag {
        runs.retain(|r| r.tags.iter().any(|t| t == tag));
    }

    // Sort: default created_at:desc
    let sort = q.sort.as_deref().unwrap_or("created_at:desc");
    if sort.contains("desc") {
        runs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    } else {
        runs.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    }

    let total = runs.len();
    let page: Vec<RunIndexEntry> = runs.into_iter().skip(offset).take(limit).collect();
    ok_paged(page, total, offset, limit).into_response()
}

pub async fn get_run(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match load_run(&state, &id) {
        Some(run) => ok(run).into_response(),
        None => not_found(&format!("Run {} not found", id)),
    }
}

pub async fn get_steps(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let run = match load_run(&state, &id) {
        Some(r) => r,
        None => return not_found(&format!("Run {} not found", id)),
    };

    let runs_dir = state.pearity_dir.join("runs");
    let mut steps: Vec<serde_json::Value> = Vec::new();
    for step_id in &run.steps {
        let step_path = runs_dir.join(format!("{}.step.json", step_id.as_str()));
        if let Ok(data) = fs::read(&step_path) {
            if let Ok(step) = serde_json::from_slice::<serde_json::Value>(&data) {
                steps.push(step);
            }
        }
    }
    ok(steps).into_response()
}

pub async fn get_step(State(state): State<AppState>, Path((id, step_id)): Path<(String, String)>) -> Response {
    let _ = match load_run(&state, &id) {
        Some(r) => r,
        None => return not_found(&format!("Run {} not found", id)),
    };
    let step_path = state.pearity_dir.join("runs").join(format!("{}.step.json", step_id));
    match fs::read(&step_path) {
        Ok(data) => match serde_json::from_slice::<serde_json::Value>(&data) {
            Ok(step) => ok(step).into_response(),
            Err(e) => internal_error(&e.to_string()),
        },
        Err(_) => not_found(&format!("Step {} not found", step_id)),
    }
}

pub fn load_run(state: &AppState, id: &str) -> Option<Run> {
    let runs_dir = state.pearity_dir.join("runs");
    // Try exact match first
    let exact = runs_dir.join(format!("{}.json", id));
    if exact.exists() {
        if let Ok(data) = fs::read(&exact) {
            return serde_json::from_slice(&data).ok();
        }
    }
    // Prefix match: scan directory
    if let Ok(entries) = fs::read_dir(&runs_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".json") && !name.contains(".step.") && name.starts_with(id) {
                if let Ok(data) = fs::read(entry.path()) {
                    return serde_json::from_slice(&data).ok();
                }
            }
        }
    }
    None
}
