use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Router,
};
use crate::{
    AppState,
    auth::{self, Claims},
    error::AppError,
    models::{RegisterUserPayload, LoginPayload, LoginResponse, User, UserRole, ApiKey},
};
use chrono::Utc;
use mongodb::bson::{doc, oid::ObjectId};
use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use validator::Validate;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/register", post(register))
        .route("/v1/login", post(login))
        .with_state(state)
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterUserPayload>,
) -> Result<impl IntoResponse, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    if state.db.users().find_one(doc! { "email": &payload.email }, None).await?.is_some() {
        return Err(AppError::InvalidInput("User with this email already exists".to_string()));
    }

    let password_hash = auth::hash_password(&payload.password)?;
    
    let new_user = User {
        id: None,
        email: payload.email,
        password_hash,
        role: UserRole::User,
        balance: 10.00, // Give some starting balance for testing
        quota_max_vms: std::env::var("DEFAULT_USER_QUOTA_VMS").unwrap_or("5".to_string()).parse().unwrap(),
        quota_max_bandwidth_gb: std::env::var("DEFAULT_USER_QUOTA_BANDWIDTH_GB").unwrap_or("50".to_string()).parse().unwrap(),
        created_at: Utc::now(),
        is_active: true,
    };

    let result = state.db.users().insert_one(new_user, None).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "user_id": result.inserted_id.as_object_id().unwrap().to_hex() }))))
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<LoginResponse>, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let user = state.db.users().find_one(doc! { "email": &payload.email, "is_active": true }, None).await?
        .ok_or(AppError::Unauthorized)?;

    if !auth::verify_password(&user.password_hash, &payload.password)? {
        return Err(AppError::Unauthorized);
    }
    
    let user_id = user.id.ok_or(AppError::InternalServerError)?;
    let token = auth::create_jwt(&user_id)?;
    
    // Create a default API key on login for user convenience
    let api_key_string: String = thread_rng().sample_iter(&Alphanumeric).take(32).map(char::from).collect();
    let api_key_hash = auth::hash_password(&api_key_string)?;

    let new_api_key = ApiKey {
        id: None,
        user_id,
        key_hash: api_key_hash,
        scopes: vec!["all".to_string()],
        created_at: Utc::now(),
        last_used_at: None,
    };
    state.db.api_keys().insert_one(new_api_key, None).await?;

    Ok(Json(LoginResponse { token, api_key: api_key_string }))
}