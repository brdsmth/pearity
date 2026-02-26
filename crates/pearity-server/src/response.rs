use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PaginationMeta>,
}

#[derive(Serialize)]
pub struct PaginationMeta {
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: ApiError,
}

pub fn ok<T: Serialize>(data: T) -> Json<ApiResponse<T>> {
    Json(ApiResponse { data, meta: None })
}

pub fn ok_paged<T: Serialize>(data: T, total: usize, offset: usize, limit: usize) -> Json<ApiResponse<T>> {
    Json(ApiResponse { data, meta: Some(PaginationMeta { total, offset, limit }) })
}

pub fn not_found(msg: &str) -> Response {
    (StatusCode::NOT_FOUND, Json(ErrorBody {
        error: ApiError { code: "not_found".into(), message: msg.into() }
    })).into_response()
}

pub fn bad_request(msg: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(ErrorBody {
        error: ApiError { code: "bad_request".into(), message: msg.into() }
    })).into_response()
}

pub fn internal_error(msg: &str) -> Response {
    (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorBody {
        error: ApiError { code: "internal_error".into(), message: msg.into() }
    })).into_response()
}
