use mongodb::{Client, Collection};
use crate::models::{User, ApiKey, Proxy, UsageRecord};
use crate::error::AppError;

#[derive(Clone)]
pub struct DB {
    client: Client,
}

impl DB {
    pub async fn init() -> Result<Self, AppError> {
        let uri = std::env::var("MONGO_URI").expect("MONGO_URI must be set");
        let client = Client::with_uri_str(&uri).await?;
        tracing::info!("Successfully connected to MongoDB.");
        Ok(Self { client })
    }

    fn get_collection<T>(&self, name: &str) -> Collection<T> {
        let db_name = std::env::var("MONGO_DATABASE").expect("MONGO_DATABASE must be set");
        self.client.database(&db_name).collection(name)
    }

    pub fn users(&self) -> Collection<User> {
        self.get_collection("users")
    }

    pub fn api_keys(&self) -> Collection<ApiKey> {
        self.get_collection("api_keys")
    }

    pub fn proxies(&self) -> Collection<Proxy> {
        self.get_collection("proxies")
    }
    
    pub fn usage_records(&self) -> Collection<UsageRecord> {
        self.get_collection("usage_records")
    }
}