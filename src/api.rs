use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use crate::game::GameState;
use crate::geometry::Point;

pub type SharedState = Arc<Mutex<GameState>>;

#[derive(Deserialize)]
pub struct PlaceFlagRequest {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: T,
}

/// Get current game state
pub async fn get_state(State(state): State<SharedState>) -> Json<GameState> {
    let game = state.lock().unwrap();
    Json(game.clone())
}

/// Place a new flag
pub async fn place_flag(
    State(state): State<SharedState>,
    Json(payload): Json<PlaceFlagRequest>,
) -> (StatusCode, Json<GameState>) {
    let mut game = state.lock().unwrap();
    game.place_flag(Point::new(payload.x, payload.y));
    (StatusCode::OK, Json(game.clone()))
}

/// Reset the game
pub async fn reset_game(State(state): State<SharedState>) -> Json<GameState> {
    let mut game = state.lock().unwrap();
    game.reset();
    Json(game.clone())
}

/// Create the API router
pub fn api_router(state: SharedState) -> Router {
    Router::new()
        .route("/state", get(get_state))
        .route("/flag", post(place_flag))
        .route("/reset", post(reset_game))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_initial_state() {
        let state: SharedState = Arc::new(Mutex::new(GameState::new()));
        let game = state.lock().unwrap();
        assert_eq!(game.flags.len(), 0);
        assert!(!game.won);
    }

    #[tokio::test]
    async fn test_place_flag_updates_state() {
        let state: SharedState = Arc::new(Mutex::new(GameState::new()));
        {
            let mut game = state.lock().unwrap();
            game.place_flag(Point::new(100.0, 100.0));
        }
        let game = state.lock().unwrap();
        assert_eq!(game.flags.len(), 1);
    }
}
