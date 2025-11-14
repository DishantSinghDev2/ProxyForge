// provisioner-worker/src/main.rs
use mongodb::{Client, bson::{doc, oid::ObjectId}};
use redis::Commands;
use serde_json::Value;
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio;

#[derive(Clone)]
struct AppState {
    db: mongodb::Database,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    println!("Provisioner worker starting...");

    let mongo_uri = std::env::var("MONGO_URI").expect("MONGO_URI must be set");
    let mongo_client = Client::with_uri_str(&mongo_uri).await.expect("Failed to connect to MongoDB");
    let db_name = std::env::var("MONGO_DATABASE").expect("MONGO_DATABASE must be set");
    let state = AppState {
        db: mongo_client.database(&db_name),
    };

    let redis_uri = std::env::var("REDIS_URI").expect("REDIS_URI must be set");
    let redis_client = redis::Client::open(redis_uri).expect("Failed to connect to Redis");
    let mut redis_conn = redis_client.get_connection().expect("Failed to get Redis connection");
    
    let queue_name = std::env::var("PROVISION_QUEUE_NAME").expect("PROVISION_QUEUE_NAME must be set");

    loop {
        // Use BRPOP for blocking pop with a timeout
        let result: Result<Vec<String>, redis::RedisError> = redis_conn.brpop(&queue_name, 5);
        if let Ok(popped_val) = result {
            if popped_val.len() > 1 {
                let job_str = &popped_val[1];
                println!("Processing job: {}", job_str);
                let job: Value = serde_json::from_str(job_str).unwrap_or_default();

                if let (Some(action), Some(proxy_id_str)) = (job["action"].as_str(), job["proxy_id"].as_str()) {
                    let proxy_id = ObjectId::parse_str(proxy_id_str).unwrap();
                    let proxies = state.db.collection::<serde_json::Value>("proxies");

                    match action {
                        "create" => {
                            if let Ok(Some(proxy)) = proxies.find_one(doc!{"_id": proxy_id}, None).await {
                                let vm_id = proxy["vm_id"].as_str().unwrap();
                                let region = proxy["region"].as_str().unwrap();

                                println!("Creating VM {} in region {}", vm_id, region);
                                let status = Command::new("sh")
                                    .arg("./infrastructure/gcp-create-vm.sh")
                                    .arg(vm_id)
                                    .arg(region)
                                    .status();
                                
                                let new_status = if status.is_ok() && status.unwrap().success() { "Active" } else { "Error" };
                                proxies.update_one(doc!{"_id": proxy_id}, doc!{"$set": {"status": new_status}}, None).await.ok();
                            }
                        }
                        "delete" => {
                            if let Ok(Some(proxy)) = proxies.find_one(doc!{"_id": proxy_id}, None).await {
                                let vm_id = proxy["vm_id"].as_str().unwrap();
                                let region = proxy["region"].as_str().unwrap();
                                let zone = format!("{}-a", region); // Assumption: use -a zone

                                println!("Deleting VM {} in zone {}", vm_id, zone);
                                let status = Command::new("gcloud")
                                    .args(&["compute", "instances", "delete", vm_id, "--zone", &zone, "--quiet"])
                                    .status();
                                
                                let new_status = if status.is_ok() && status.unwrap().success() { "Terminated" } else { "Error" };
                                proxies.update_one(doc!{"_id": proxy_id}, doc!{"$set": {"status": new_status}}, None).await.ok();
                            }
                        }
                        _ => println!("Unknown action: {}", action),
                    }
                }
            }
        }
        // Brief sleep to prevent tight loop if Redis connection fails
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}