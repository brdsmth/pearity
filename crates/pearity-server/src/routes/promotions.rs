use axum::{extract::State, response::{IntoResponse, Response}, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use pearity_core::{promote::PromotionEngine, ContentHash};
use crate::{response::{ok, internal_error, bad_request}, state::AppState};

#[derive(Serialize)]
pub struct PromotionInfo {
    pub stage: String,
    pub run_id: Option<String>,
}

pub async fn list_promotions(State(state): State<AppState>) -> Response {
    let stages = match state.ref_store.list_promotions() {
        Ok(s) => s,
        Err(e) => return internal_error(&e.to_string()),
    };
    let items: Vec<PromotionInfo> = stages.into_iter().map(|stage| {
        let run_id = state.ref_store.get_promotion(&stage).ok().flatten().map(|id| id.to_string());
        PromotionInfo { stage, run_id }
    }).collect();
    ok(items).into_response()
}

#[derive(Deserialize)]
pub struct PromoteBody {
    pub run_id: String,
    pub stage: String,
}

pub async fn do_promote(State(state): State<AppState>, Json(body): Json<PromoteBody>) -> Response {
    if body.run_id.is_empty() || body.stage.is_empty() {
        return bad_request("run_id and stage are required");
    }
    let engine = PromotionEngine::new(
        Arc::clone(&state.store) as Arc<dyn pearity_core::Store>,
        Arc::clone(&state.ref_store),
        state.pearity_dir.clone(),
    );
    match engine.promote(&ContentHash(body.run_id), &body.stage) {
        Ok(()) => ok(serde_json::json!({ "promoted": true })).into_response(),
        Err(e) => internal_error(&e.to_string()),
    }
}
