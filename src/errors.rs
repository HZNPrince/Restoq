use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("invalid request: {0}")]
    BadRequest(String),
    #[error("resource not found")]
    NotFound,
    #[error("postgres error: {0}")]
    Postgres(#[from] sqlx::Error),
    #[error("redis error: {0}")]
    Redis(#[from] redis::RedisError),
    #[cfg(feature = "kafka")]
    #[error("kafka error: {0}")]
    Kafka(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message.clone()),
            AppError::NotFound => (StatusCode::NOT_FOUND, "resource not found".to_string()),
            AppError::Postgres(error) => {
                tracing::error!(?error, "postgres operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "storage operation failed".to_string(),
                )
            }
            AppError::Redis(error) => {
                tracing::error!(?error, "redis operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cache operation failed".to_string(),
                )
            }
            #[cfg(feature = "kafka")]
            AppError::Kafka(message) => {
                tracing::error!(message, "kafka operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "event stream operation failed".to_string(),
                )
            }
            AppError::Serialization(error) => {
                tracing::error!(?error, "serialization failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "serialization failed".to_string(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
