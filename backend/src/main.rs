use axum::{routing::get, Router, Json};
use serde::Serialize;
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod types;
mod price_aggregator;
mod pyth_client;
mod switchboard_client;
mod oracle_manager;

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/oracle/price/:symbol", get(price));

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://localhost:8080");

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}

async fn price(axum::extract::Path(symbol): axum::extract::Path<String>) -> Json<serde_json::Value> {
    match oracle_manager::get_price(&symbol) {
        Some(p) => Json(serde_json::json!({
            "symbol": p.symbol,
            "price": p.price,
            "timestamp": p.timestamp
        })),
        None => Json(serde_json::json!({ "error": "price not found" })),
    }
}

