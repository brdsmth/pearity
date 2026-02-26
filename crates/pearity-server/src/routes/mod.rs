pub mod branches;
pub mod diff;
pub mod evals;
pub mod promotions;
pub mod replay;
pub mod runs;
pub mod stats;

use axum::{routing::{get, post}, Router};
use crate::state::AppState;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/runs", get(runs::list_runs))
        .route("/runs/{id}", get(runs::get_run))
        .route("/runs/{id}/steps", get(runs::get_steps))
        .route("/runs/{id}/steps/{step_id}", get(runs::get_step))
        .route("/diff", get(diff::get_diff))
        .route("/branches", get(branches::list_branches))
        .route("/tags", get(branches::list_tags))
        .route("/promotions", get(promotions::list_promotions))
        .route("/evals/{run_id}", get(evals::get_evals))
        .route("/stats", get(stats::get_stats))
        .route("/replay", post(replay::do_replay))
        .route("/promote", post(promotions::do_promote))
}
