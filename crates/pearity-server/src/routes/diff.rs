use axum::{extract::{Query, State}, response::{IntoResponse, Response}};
use serde::Deserialize;
use pearity_core::diff;
use crate::{response::{ok, not_found, bad_request}, state::AppState};
use super::runs::load_run;

#[derive(Deserialize)]
pub struct DiffQuery {
    pub a: Option<String>,
    pub b: Option<String>,
}

pub async fn get_diff(State(state): State<AppState>, Query(q): Query<DiffQuery>) -> Response {
    let (a_id, b_id) = match (q.a, q.b) {
        (Some(a), Some(b)) => (a, b),
        _ => return bad_request("Both 'a' and 'b' query parameters are required"),
    };

    let run_a = match load_run(&state, &a_id) {
        Some(r) => r,
        None => return not_found(&format!("Run {} not found", a_id)),
    };
    let run_b = match load_run(&state, &b_id) {
        Some(r) => r,
        None => return not_found(&format!("Run {} not found", b_id)),
    };

    let diff_result = diff::diff_runs(&run_a, &run_b);
    ok(diff_result).into_response()
}
