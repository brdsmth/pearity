use axum::{extract::State, response::{IntoResponse, Response}, Json};
use serde::Deserialize;
use std::{fs, sync::Arc};
use pearity_core::{replay::{ReplayEngine, ReplayConfig, ReplayMode}, ContentHash};
use crate::{response::{ok, internal_error, bad_request}, state::AppState};

#[derive(Deserialize)]
pub struct ReplayBody {
    pub run_id: String,
    pub mode: Option<String>,
}

pub async fn do_replay(State(state): State<AppState>, Json(body): Json<ReplayBody>) -> Response {
    if body.run_id.is_empty() {
        return bad_request("run_id is required");
    }
    let mode = match body.mode.as_deref().unwrap_or("frozen") {
        "live" => ReplayMode::Live,
        "hybrid" => ReplayMode::Hybrid,
        _ => ReplayMode::Frozen,
    };
    let engine = ReplayEngine::new(
        Arc::clone(&state.store) as Arc<dyn pearity_core::Store>,
        Arc::clone(&state.ref_store),
    );
    let config = ReplayConfig {
        mode,
        source_run_id: ContentHash(body.run_id),
        re_execute_steps: None,
        config_overrides: None,
        input_overrides: None,
    };
    match engine.replay_frozen(&config) {
        Ok(new_run) => {
            // Persist the replayed run
            let run_path = state.pearity_dir.join("runs").join(format!("{}.json", new_run.id.as_str()));
            if let Ok(data) = serde_json::to_vec_pretty(&new_run) {
                let _ = fs::write(&run_path, data);
            }
            ok(serde_json::json!({ "new_run_id": new_run.id.as_str() })).into_response()
        }
        Err(e) => internal_error(&e.to_string()),
    }
}
