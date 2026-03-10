pub mod models;
pub mod repositories;
pub mod services;
pub mod controllers;

use axum::{Router, routing::get};
use tower_http::cors::{CorsLayer, Any};
use std::env;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let mock_db_enabled = env::var("MOCK_DB")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = if mock_db_enabled {
        Router::new()
            .route("/health", get(|| async { "OK" }))
            .nest("/api/admin", controllers::admin_post_controller::router_mock())
            .nest("/api", controllers::post_controller::router_mock())
            .layer(cors)
    } else {
        let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&db_url)
            .await
            .expect("Failed to create pool");

        Router::new()
            .route("/health", get(|| async { "OK" }))
            .nest("/api/admin/auth", controllers::auth_controller::router(pool.clone()))
            .nest("/api/admin", controllers::admin_post_controller::router(pool.clone()))
            .nest("/api", controllers::post_controller::router(pool.clone()))
            .layer(cors)
    };

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Server running on port 8080");
    axum::serve(listener, app).await.unwrap();
}
