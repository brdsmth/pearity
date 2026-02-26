use axum::{extract::State, response::{IntoResponse, Response}};
use serde::Serialize;
use chrono::Utc;
use crate::{response::{ok, internal_error}, state::AppState};

#[derive(Serialize)]
pub struct Stats {
    pub total_runs: usize,
    pub runs_today: usize,
    pub total_branches: usize,
    pub total_tokens: u64,
    pub total_cost_usd: f64,
}

pub async fn get_stats(State(state): State<AppState>) -> Response {
    let runs = match state.index.list_all() {
        Ok(r) => r,
        Err(e) => return internal_error(&e.to_string()),
    };

    let today = Utc::now().date_naive();
    let runs_today = runs.iter()
        .filter(|r| r.created_at.date_naive() == today)
        .count();

    let total_tokens: u64 = runs.iter().map(|r| r.total_tokens).sum();
    let total_cost_usd: f64 = runs.iter().filter_map(|r| r.cost_estimate_usd).sum();

    let total_branches = state.ref_store.list_branches().unwrap_or_default().len();

    ok(Stats {
        total_runs: runs.len(),
        runs_today,
        total_branches,
        total_tokens,
        total_cost_usd,
    }).into_response()
}
