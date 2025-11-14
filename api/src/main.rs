use axum::{Router, Server};
use std::net::SocketAddr;
use tokio;
use dotenvy::dotenv;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod auth;
mod db;
mod error;
mod models;
mod routes;
mod middleware;

// Application State
#[derive(Clone)]
pub struct AppState {
    db: db::DB,
    redis: Arc<redis::Client>,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    
    // Initialize tracing (logging)
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "proxyforge_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize Database & Redis connections
    let db = db::DB::init().await.expect("Failed to connect to MongoDB");
    let redis_uri = std::env::var("REDIS_URI").expect("REDIS_URI must be set");
    let redis_client = Arc::new(redis::Client::open(redis_uri).expect("Failed to connect to Redis"));

    let app_state = AppState {
        db,
        redis: redis_client,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .merge(routes::auth::create_router(app_state.clone()))
        .merge(routes::proxies::create_router(app_state.clone()))
        .merge(routes::usage::create_router(app_state.clone()))
        .merge(routes::metrics::create_router(app_state.clone()))
        .merge(routes::regions::create_router(app_state.clone())) // <-- ADD THIS LINE
        .layer(cors);

    let port: u16 = std::env::var("API_PORT")
        .unwrap_or("3000".to_string())
        .parse()
        .expect("API_PORT must be a valid number");
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    
    tracing::debug!("listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}