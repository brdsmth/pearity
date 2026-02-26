use axum::{extract::{Path, State}, response::{IntoResponse, Response}};
use pearity_core::eval::{EvalSuite, TokenBudgetEval, StepCountEval};
use crate::{response::{ok, not_found}, state::AppState};
use super::runs::load_run;

pub async fn get_evals(State(state): State<AppState>, Path(run_id): Path<String>) -> Response {
    let run = match load_run(&state, &run_id) {
        Some(r) => r,
        None => return not_found(&format!("Run {} not found", run_id)),
    };

    // Run built-in eval suite
    let suite = EvalSuite {
        name: "built-in".to_string(),
        evals: vec![
            Box::new(TokenBudgetEval { max_tokens: 100_000 }),
            Box::new(StepCountEval { max_steps: 50 }),
        ],
    };
    let report = suite.run(&run, None);
    ok(report).into_response()
}
