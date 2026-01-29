use axum::Router;
use std::sync::{Arc, Mutex};
use tower_http::services::ServeDir;

use flags::api::{api_router, SharedState};
use flags::game::GameState;

#[tokio::main]
async fn main() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    let app = Router::new()
        .nest("/api", api_router(state))
        .fallback_service(ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running at http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
