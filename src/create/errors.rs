use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Error, Debug, Serialize)]
pub enum CreateError {
    #[error("Validation errors: {0}")]
    InvalidRequest(#[from] ValidationErrors),

    #[error("Duplicate object definition")]
    DuplicateObject,

    #[error("Error reading existing object definitions")]
    ReadObjectDefinitions,
}

impl IntoResponse for CreateError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            CreateError::InvalidRequest(errors) => (
                axum::http::StatusCode::BAD_REQUEST,
                serde_json::json!({
                    "message": "Validation errors",
                    "errors": errors.field_errors()
                }),
            ),
            CreateError::DuplicateObject => (
                axum::http::StatusCode::CONFLICT,
                serde_json::json!({"message": "Duplicate object definition"}),
            ),
            CreateError::ReadObjectDefinitions => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({"message": "Error reading existing object definitions"}),
            ),
        };

        (status, Json(message)).into_response()
    }
}
