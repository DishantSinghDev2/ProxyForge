use axum::{extract::State, routing::get, Json, Router};
use crate::AppState;
use serde::Serialize;

#[derive(Serialize)]
struct Region {
    id: &'static str,
    name: &'static str,
    price_hint_per_hour: f64,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/regions", get(list_regions))
        .with_state(state)
}

// Handler to list available GCP regions and pricing hints
async fn list_regions() -> Json<Vec<Region>> {
    // In a real application, this might be configurable or fetched from a GCP pricing API.
    let regions = vec![
        Region { id: "us-central1", name: "Iowa, USA", price_hint_per_hour: 0.021 },
        Region { id: "us-east1", name: "South Carolina, USA", price_hint_per_hour: 0.024 },
        Region { id: "europe-west1", name: "Belgium", price_hint_per_hour: 0.025 },
        Region { id: "asia-southeast1", name: "Singapore", price_hint_per_hour: 0.028 },
    ];
    Json(regions)
}