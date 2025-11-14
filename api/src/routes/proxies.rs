use axum::{
    extract::{State, Json, Path, Extension},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, delete},
    Router, middleware,
};
use crate::{
    AppState, auth,
    error::AppError,
    models::{CreateProxyPayload, Proxy, User, ProxyStatus},
};
use chrono::{Utc, Duration};
use mongodb::bson::{doc, oid::ObjectId};
use validator::Validate;
use serde_json::json;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/proxies", post(create_proxy).delete(delete_proxy))
        .route("/v1/proxies/:id", get(get_proxy))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth::require_auth))
}

async fn create_proxy(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<CreateProxyPayload>,
) -> Result<impl IntoResponse, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    
    // Check user quota
    let user_id = user.id.unwrap();
    let current_proxies = state.db.proxies().count_documents(doc! { "user_id": user_id, "status": { "$in": ["Pending", "Active"] } }, None).await?;
    if current_proxies >= user.quota_max_vms as u64 {
        return Err(AppError::Forbidden);
    }

    // Check balance (simple check)
    if user.balance < 0.50 { // Assume min cost is $0.50
        return Err(AppError::Forbidden);
    }

    let proxy_id = ObjectId::new();
    let new_proxy = Proxy {
        id: Some(proxy_id),
        user_id,
        region: payload.region.clone(),
        proxy_type: payload.proxy_type,
        status: ProxyStatus::Pending,
        host: None, port: None, username: None, password: None, wireguard_config: None,
        vm_id: format!("proxy-{}", proxy_id.to_hex()), // Tentative VM ID
        created_at: Utc::now(),
        expires_at: Utc::now() + Duration::hours(payload.ttl_hours as i64),
    };

    state.db.proxies().insert_one(&new_proxy, None).await?;
    
    // Push job to Redis queue for provisioner
    let mut redis_conn = state.redis.get_async_connection().await?;
    let queue_name = std::env::var("PROVISION_QUEUE_NAME").expect("PROVISION_QUEUE_NAME must be set");
    let job = json!({ "action": "create", "proxy_id": proxy_id.to_hex() });
    
    redis::cmd("LPUSH").arg(&queue_name).arg(job.to_string()).query_async(&mut redis_conn).await?;

    Ok((StatusCode::ACCEPTED, Json(new_proxy)))
}

async fn get_proxy(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(proxy_id): Path<String>,
) -> Result<Json<Proxy>, AppError> {
    let oid = ObjectId::parse_str(&proxy_id).map_err(|_| AppError::NotFound("Invalid proxy ID".to_string()))?;
    let proxy = state.db.proxies().find_one(doc! { "_id": oid, "user_id": user.id.unwrap() }, None).await?
        .ok_or(AppError::NotFound("Proxy not found".to_string()))?;
    Ok(Json(proxy))
}

async fn delete_proxy(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<serde_json::Value>, // Simple payload like { "proxy_id": "..." }
) -> Result<StatusCode, AppError> {
    let proxy_id = payload["proxy_id"].as_str().ok_or(AppError::InvalidInput("proxy_id is required".to_string()))?;
    let oid = ObjectId::parse_str(proxy_id).map_err(|_| AppError::InvalidInput("Invalid proxy_id format".to_string()))?;
    
    // Mark as Deleting
    let result = state.db.proxies().update_one(
        doc! { "_id": oid, "user_id": user.id.unwrap() },
        doc! { "$set": { "status": "Deleting" } },
        None
    ).await?;

    if result.matched_count == 0 {
        return Err(AppError::NotFound("Proxy not found or you don't have permission".to_string()));
    }
    
    // Push job to Redis queue for provisioner
    let mut redis_conn = state.redis.get_async_connection().await?;
    let queue_name = std::env::var("PROVISION_QUEUE_NAME").expect("PROVISION_QUEUE_NAME must be set");
    let job = json!({ "action": "delete", "proxy_id": proxy_id });
    
    redis::cmd("LPUSH").arg(&queue_name).arg(job.to_string()).query_async(&mut redis_conn).await?;

    Ok(StatusCode::ACCEPTED)
}