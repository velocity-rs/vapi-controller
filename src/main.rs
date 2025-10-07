use std::sync::Arc;

use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};

use kube::{Api, Client, client};
use log::info;

mod create;
mod utils;

pub(crate) const SYSTEM_NAMESPACE: &str = "velocity-system";

#[derive(Clone)]
pub(crate) struct AppState {
    client: Client,
}

#[tokio::main]
async fn main() {
    if let Some(log_levels) = config::get("log_levels") {
        log::setup(log_levels)
    }
    info!("Configuration & Logger setup completed");

    let client = client::Client::try_default()
        .await
        .expect("Failed to create K8s client");

    let state = AppState { client: client };

    info!("Setting up router");
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/controller/v1.0.0", post(create::create_object_defn))
        .with_state(state);

    info!("Router setup completed");

    let mut addr = config::get::<String>("server.addr").unwrap_or("0.0.0.0".to_string());
    let port = config::get::<String>("server.port").unwrap_or("8088".to_string());

    addr.push_str(":");
    addr.push_str(&port);

    let listener = tokio::net::TcpListener::bind(addr.clone()).await.unwrap();

    info!("Starting server on TCP Listener at {}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> (StatusCode, &'static str) {
    (StatusCode::OK, "OK")
}
