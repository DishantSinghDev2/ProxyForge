use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("MongoDB error")]
    Mongo(#[from] mongodb::error::Error),
    #[error("BSON serialization error")]
    Bson(#[from] mongodb::bson::de::Error),
    #[error("Redis error")]
    Redis(#[from] redis::RedisError),
    #[error("JWT error")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error("Password hashing error")]
    PasswordHash(#[from] argon2::password_hash::Error),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Item not found: {0}")]
    NotFound(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Authentication failed")]
    Unauthorized,
    #[error("Action forbidden")]
    Forbidden,
    #[error("Provisioning queue is full or unavailable")]
    QueueError,
    #[error("Internal server error")]
    InternalServerError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Mongo(e) => {
                tracing::error!("MongoDB error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())
            }
            AppError::Bson(e) => {
                tracing::error!("BSON error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Data serialization error".to_string())
            }
            AppError::Redis(e) => {
                tracing::error!("Redis error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Cache service error".to_string())
            }
            AppError::Jwt(_) => (StatusCode::UNAUTHORIZED, "Invalid or expired token".to_string()),
            AppError::PasswordHash(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal security error".to_string()),
            AppError::Validation(message) => (StatusCode::BAD_REQUEST, message),
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::InvalidInput(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden".to_string()),
            AppError::QueueError => (StatusCode::SERVICE_UNAVAILABLE, "Provisioning service is busy, please try again later".to_string()),
            AppError::InternalServerError => (StatusCode::INTERNAL_SERVER_ERROR, "An internal error occurred".to_string()),
        };

        let body = Json(json!({ "error": error_message }));
        (status, body).into_response()
    }
}