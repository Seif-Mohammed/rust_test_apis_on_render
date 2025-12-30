use axum::{routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Deserialize)]
struct TestRequest { name: String }

#[derive(Serialize)]
struct TestResponse { message: String, status: String }

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello from Rust on Render!" }))
        .route("/test", post(handle_post));

    // READ THE PORT FROM ENVIRONMENT VARIABLE (Default to 10000 for Render)
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "10000".to_string())
        .parse::<u16>()
        .expect("PORT must be a number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    
    println!("Listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn handle_post(Json(payload): Json<TestRequest>) -> Json<TestResponse> {
    Json(TestResponse {
        message: format!("Hello, {}! Render is working.", payload.name),
        status: "Success".to_string(),
    })
}