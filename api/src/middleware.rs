use crate::{error::AppError, AppState};
use axum::{
    extract::{MatchedPath, State},
    http::Request,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use redis::AsyncCommands;

pub async fn rate_limit<B>(
    State(state): State<AppState>,
    req: Request<B>,
    next: Next,
) -> Result<Response, AppError> {
    // A simple per-IP rate limiter. Production should use API keys.
    let ip = req.headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .or_else(|| req.extensions().get::<axum::extract::ConnectInfo<std::net::SocketAddr>>().map(|ci| ci.0.ip().to_string()))
        .unwrap_or_else(|| "127.0.0.1".to_string());
        
    let rate_limit_per_minute: usize = std::env::var("RATE_LIMIT_PER_MINUTE")
        .unwrap_or("100".to_string()).parse().unwrap_or(100);

    let key = format!("rate_limit:{}", ip);
    let mut conn = state.redis.get_async_connection().await?;
    
    let count: usize = conn.incr(&key, 1).await?;

    if count == 1 {
        // Set expiry on the first request in the window
        conn.expire(&key, 60).await?;
    }

    if count > rate_limit_per_minute {
        return Err(AppError::Forbidden); // Or a specific "Too Many Requests" error
    }

    Ok(next.run(req).await)
}