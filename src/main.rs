use axum::{Router, routing::get};

use crate::{config::database, handlers::health::health};

mod config;
mod errors;
mod handlers;
mod models;
mod repositories;
mod services;

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:3000";

    dotenvy::dotenv().ok();

    let pool = database::connect()
        .await
        .expect("Failed to connect database");

    let app = Router::new().route("/health", get(health)).with_state(pool);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("Server listening at {}", addr);

    axum::serve(listener, app).await.unwrap();
}
