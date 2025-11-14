use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use mongodb::bson::{doc, oid::ObjectId};
use serde::{Deserialize, Serialize};
use crate::{
    db::DB,
    error::AppError,
    models::{User, Proxy, ProxyType},
    auth::{self, Claims},
};
use chrono::{Utc, Duration};

#[derive(Deserialize)]
pub struct RegisterUserPayload {
    email: String,
    password: String,
    plan: String,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    email: String,
    password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    token: String,
}

#[derive(Deserialize)]
pub struct CreateProxyPayload {
    proxy_type: ProxyType,
    region: String,
    ttl_hours: u32,
}


async fn register(
    State(db): State<DB>,
    Json(payload): Json<RegisterUserPayload>,
) -> Result<impl IntoResponse, AppError> {
    if db.find_user_by_email(&payload.email).await?.is_some() {
        return Err(AppError::InvalidInput("User already exists".to_string()));
    }

    let password_hash = auth::hash_password(&payload.password)?;

    let new_user = User {
        id: None,
        email: payload.email,
        password_hash,
        plan: payload.plan,
        role: "user".to_string(),
        created_at: Utc::now(),
    };

    let result = db.users().insert_one(new_user, None).await?;
    Ok((StatusCode::CREATED, Json(json!({"user_id": result.inserted_id}))))
}

async fn login(
    State(db): State<DB>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<LoginResponse>, AppError> {
    let user = db.find_user_by_email(&payload.email).await?
        .ok_or(AppError::Unauthorized)?;

    if !auth::verify_password(&user.password_hash, &payload.password)? {
        return Err(AppError::Unauthorized);
    }

    let token = auth::create_jwt(&user)?;
    Ok(Json(LoginResponse { token }))
}

async fn create_proxy(
    claims: Claims,
    State(db): State<DB>,
    Json(payload): Json<CreateProxyPayload>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = ObjectId::parse_str(&claims.sub).map_err(|_| AppError::InvalidInput("Invalid user ID".to_string()))?;

    // In a real implementation, this would push a job to Redis for the provisioner-worker
    // For now, we create a placeholder proxy object.
    let new_proxy = Proxy {
        id: None,
        user_id,
        region: payload.region,
        proxy_type: payload.proxy_type,
        status: crate::models::ProxyStatus::Pending,
        host: None,
        port: None,
        username: None,
        password: None,
        wireguard_config: None,
        vm_id: "pending-provision".to_string(),
        created_at: Utc::now(),
        expires_at: Utc::now() + Duration::hours(payload.ttl_hours as i64),
    };

    let result = db.proxies().insert_one(new_proxy, None).await?;
    
    // Here you would publish a job to Redis, e.g.,
    // redis_conn.publish("provision_queue", json!({"proxy_id": result.inserted_id}).to_string())

    Ok((StatusCode::ACCEPTED, Json(json!({"proxy_id": result.inserted_id}))))
}

async fn get_proxy(
    claims: Claims,
    State(db): State<DB>,
    Path(proxy_id): Path<String>,
) -> Result<Json<Proxy>, AppError> {
    let oid = ObjectId::parse_str(&proxy_id).map_err(|_| AppError::NotFound("Invalid proxy ID".to_string()))?;
    let user_id = ObjectId::parse_str(&claims.sub).map_err(|_| AppError::InternalServerError)?;

    let proxy = db.proxies().find_one(doc! { "_id": oid, "user_id": user_id }, None).await?
        .ok_or(AppError::NotFound("Proxy not found".to_string()))?;
    
    Ok(Json(proxy))
}

pub fn create_router(db: DB) -> Router {
    Router::new()
        .route("/v1/register", post(register))
        .route("/v1/login", post(login))
        .route("/v1/proxies", post(create_proxy))
        .route("/v1/proxies/:id", get(get_proxy))
        // Add other routes here...
        .with_state(db)
}