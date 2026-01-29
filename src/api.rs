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

#[derive(Deserialize)]
pub struct UpdateFlagRequest {
    pub index: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Deserialize)]
pub struct RemoveFlagRequest {
    pub index: usize,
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

/// Update a flag's position (for dragging)
pub async fn update_flag(
    State(state): State<SharedState>,
    Json(payload): Json<UpdateFlagRequest>,
) -> (StatusCode, Json<GameState>) {
    let mut game = state.lock().unwrap();
    game.update_flag_position(payload.index, Point::new(payload.x, payload.y));
    (StatusCode::OK, Json(game.clone()))
}

/// Remove a flag
pub async fn remove_flag(
    State(state): State<SharedState>,
    Json(payload): Json<RemoveFlagRequest>,
) -> (StatusCode, Json<GameState>) {
    let mut game = state.lock().unwrap();
    game.remove_flag(payload.index);
    (StatusCode::OK, Json(game.clone()))
}

/// Reset the game
pub async fn reset_game(State(state): State<SharedState>) -> Json<GameState> {
    let mut game = state.lock().unwrap();
    game.reset();
    Json(game.clone())
}

/// Game tick (update simulation)
pub async fn tick(State(state): State<SharedState>) -> Json<GameState> {
    let mut game = state.lock().unwrap();
    game.tick();
    Json(game.clone())
}

/// Toggle debug mode
pub async fn toggle_debug(State(state): State<SharedState>) -> Json<GameState> {
    let mut game = state.lock().unwrap();
    game.toggle_debug();
    Json(game.clone())
}

/// Create the API router
pub fn api_router(state: SharedState) -> Router {
    Router::new()
        .route("/state", get(get_state))
        .route("/flag", post(place_flag))
        .route("/flag/update", post(update_flag))
        .route("/flag/remove", post(remove_flag))
        .route("/reset", post(reset_game))
        .route("/tick", post(tick))
        .route("/debug", post(toggle_debug))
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
        assert_eq!(game.focus_points.len(), 5);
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

    #[tokio::test]
    async fn test_remove_flag_updates_state() {
        let state: SharedState = Arc::new(Mutex::new(GameState::new()));
        {
            let mut game = state.lock().unwrap();
            game.place_flag(Point::new(100.0, 100.0));
            game.place_flag(Point::new(200.0, 100.0));
        }
        {
            let mut game = state.lock().unwrap();
            game.remove_flag(0);
        }
        let game = state.lock().unwrap();
        assert_eq!(game.flags.len(), 1);
    }

    #[tokio::test]
    async fn test_update_flag_position() {
        let state: SharedState = Arc::new(Mutex::new(GameState::new()));
        {
            let mut game = state.lock().unwrap();
            game.place_flag(Point::new(100.0, 100.0));
        }
        {
            let mut game = state.lock().unwrap();
            game.update_flag_position(0, Point::new(200.0, 200.0));
        }
        let game = state.lock().unwrap();
        assert!((game.flags[0].x - 200.0).abs() < 1e-10);
    }
}
