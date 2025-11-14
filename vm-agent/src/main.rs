use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;
use reqwest;
use std::process::Command;

#[derive(Serialize, Deserialize)]
struct BandwidthReport {
    vm_id: String,
    bytes_in: u64,
    bytes_out: u64,
}

#[tokio::main]
async fn main() {
    println!("Starting ProxyForge VM Agent...");

    let api_host = std::env::var("API_HOST").expect("API_HOST env var must be set");
    let internal_api_key = std::env::var("INTERNAL_API_KEY").expect("INTERNAL_API_KEY env var must be set");
    let vm_id = std::env::var("VM_ID").expect("VM_ID env var must be set");

    let client = reqwest::Client::new();
    let report_url = format!("{}/v1/metrics/vm", api_host);

    loop {
        // --- 1. Get Bandwidth Usage from vnstat ---
        let output = Command::new("vnstat")
            .arg("--json")
            .arg("d") // Daily stats
            .arg("1") // Only today
            .output();

        let mut bytes_in = 0;
        let mut bytes_out = 0;

        if let Ok(output) = output {
            let json_str = String::from_utf8_lossy(&output.stdout);
            if let Ok(vnstat_data) = serde_json::from_str::<serde_json::Value>(&json_str) {
                // Assuming default interface 'eth0'
                if let Some(today) = vnstat_data["interfaces"][0]["traffic"]["day"].get(0) {
                    bytes_in = today["rx"].as_u64().unwrap_or(0) * 1024; // vnstat reports in KiB
                    bytes_out = today["tx"].as_u64().unwrap_or(0) * 1024;
                }
            }
        } else {
            eprintln!("Failed to execute vnstat. Is it installed?");
        }
        
        println!("Current usage: IN={} bytes, OUT={} bytes", bytes_in, bytes_out);

        // --- 2. Report to API ---
        let report = BandwidthReport {
            vm_id: vm_id.clone(),
            bytes_in,
            bytes_out,
        };

        let res = client.post(&report_url)
            .header("X-Internal-Api-Key", &internal_api_key)
            .json(&report)
            .send()
            .await;

        match res {
            Ok(response) => {
                if response.status().is_success() {
                    println!("Successfully reported metrics.");
                    // The server response could contain commands to execute, e.g., IP rotation
                    // let commands = response.json::<Vec<String>>().await;
                } else {
                    eprintln!("Failed to report metrics: HTTP {}", response.status());
                }
            }
            Err(e) => {
                eprintln!("Error reporting metrics: {}", e);
            }
        }
        
        // Report every 30 seconds
        sleep(Duration::from_secs(30)).await;
    }
}