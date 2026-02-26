use axum::{extract::State, response::{IntoResponse, Response}};
use serde::Serialize;
use crate::{response::{ok, internal_error}, state::AppState};

#[derive(Serialize)]
pub struct BranchInfo {
    pub name: String,
    pub run_id: Option<String>,
}

pub async fn list_branches(State(state): State<AppState>) -> Response {
    let branches = match state.ref_store.list_branches() {
        Ok(b) => b,
        Err(e) => return internal_error(&e.to_string()),
    };
    let items: Vec<BranchInfo> = branches.into_iter().map(|name| {
        let run_id = state.ref_store.get_branch(&name).ok().flatten().map(|id| id.to_string());
        BranchInfo { name, run_id }
    }).collect();
    ok(items).into_response()
}

pub async fn list_tags(State(state): State<AppState>) -> Response {
    let tags = match state.ref_store.list_tags() {
        Ok(t) => t,
        Err(e) => return internal_error(&e.to_string()),
    };
    let items: Vec<BranchInfo> = tags.into_iter().map(|name| {
        let run_id = state.ref_store.get_tag(&name).ok().flatten().map(|id| id.to_string());
        BranchInfo { name, run_id }
    }).collect();
    ok(items).into_response()
}
