use crate::{error::AppError, models::User, AppState};
use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    headers::{authorization::Bearer, Authorization},
    http::{request::Parts, Request, StatusCode},
    middleware::Next,
    response::Response,
    RequestPartsExt, TypedHeader,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user_id
    pub exp: i64,
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    Ok(argon2.hash_password(password.as_bytes(), &salt)?.to_string())
}

pub fn verify_password(hash: &str, password: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(hash)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

pub fn create_jwt(user_id: &ObjectId) -> Result<String, AppError> {
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let expiration_seconds: i64 = std::env::var("JWT_EXPIRATION_SECONDS")
        .unwrap_or("3600".to_string()).parse().unwrap_or(3600);
    let expiration = (Utc::now() + Duration::seconds(expiration_seconds)).timestamp();

    let claims = Claims { sub: user_id.to_hex(), exp: expiration };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(jwt_secret.as_ref())).map_err(AppError::from)
}

#[async_trait]
impl<S> FromRequestParts<S> for Claims where S: Send + Sync {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthorized)?;
        
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let token_data = decode::<Claims>(
            bearer.token(),
            &DecodingKey::from_secret(jwt_secret.as_ref()),
            &Validation::default(),
        ).map_err(|_| AppError::Unauthorized)?;

        Ok(token_data.claims)
    }
}

pub async fn require_auth(
    claims: Claims,
    State(state): State<AppState>,
    mut request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, AppError> {
    let user_id = ObjectId::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;
    let user = state.db.users().find_one(mongodb::bson::doc! { "_id": user_id, "is_active": true }, None).await?
        .ok_or(AppError::Unauthorized)?;
    
    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing_and_verification() {
        let password = "mySecurePassword123";
        
        // 1. Hash the password
        let hash_result = hash_password(password);
        assert!(hash_result.is_ok());
        let hash = hash_result.unwrap();

        // Ensure the hash is not the same as the password
        assert_ne!(password, hash);

        // 2. Verify the correct password
        let verification_result = verify_password(&hash, password);
        assert!(verification_result.is_ok());
        assert!(verification_result.unwrap());

        // 3. Verify an incorrect password
        let wrong_password = "notMyPassword";
        let verification_result_fail = verify_password(&hash, wrong_password);
        assert!(verification_result_fail.is_ok());
        assert!(!verification_result_fail.unwrap());
    }
}