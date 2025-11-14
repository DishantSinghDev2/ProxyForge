use mongodb::bson::{doc, oid::ObjectId};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum UserRole {
    User,
    Reseller,
    Admin,
}

#[derive(Serialize, Deserialize, Debug, Validate)]
pub struct User {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    #[validate(email)]
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: UserRole,
    pub balance: f64, // Account balance in USD
    pub quota_max_vms: u32,
    pub quota_max_bandwidth_gb: u64,
    pub created_at: DateTime<Utc>,
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ApiKey {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub key_hash: String, // Store hash of the key, not the key itself
    pub scopes: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ProxyType {
    Socks5,
    Http,
    Wireguard,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ProxyStatus {
    Pending,
    Active,
    Error,
    Deleting,
    Terminated,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Proxy {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub region: String,
    pub proxy_type: ProxyType,
    pub status: ProxyStatus,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub wireguard_config: Option<String>,
    pub vm_id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UsageRecord {
    pub proxy_id: ObjectId,
    pub user_id: ObjectId,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub timestamp: DateTime<Utc>,
}

// ... other models for requests/responses ...
#[derive(Deserialize, Validate)]
pub struct RegisterUserPayload {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct LoginPayload {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub api_key: String, // Return a new API key on login for convenience
}

#[derive(Deserialize, Validate)]
pub struct CreateProxyPayload {
    pub proxy_type: ProxyType,
    #[validate(length(min = 2))]
    pub region: String,
    pub ttl_hours: u32,
}