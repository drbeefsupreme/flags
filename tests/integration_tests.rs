use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use std::sync::{Arc, Mutex};

use flags::api::{api_router, SharedState};
use flags::game::GameState;

fn create_test_app() -> axum::Router {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));
    api_router(state)
}

#[tokio::test]
async fn test_get_initial_state() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/state")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(state.flags.len(), 0);
    assert!(!state.won);
}

#[tokio::test]
async fn test_place_flag() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));
    let app = api_router(state.clone());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/flag")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"x": 100, "y": 100}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let game_state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(game_state.flags.len(), 1);
}

#[tokio::test]
async fn test_reset_game() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // First place a flag
    {
        let mut game = state.lock().unwrap();
        game.place_flag(flags::geometry::Point::new(100.0, 100.0));
    }

    let app = api_router(state.clone());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/reset")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let game_state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(game_state.flags.len(), 0);
    assert!(!game_state.won);
}

#[tokio::test]
async fn test_win_condition_via_api() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Place 5 flags in a small pentagon pattern
    let center_x = 300.0;
    let center_y = 300.0;
    let radius = 70.0;

    for i in 0..5 {
        let angle = std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
        let x = center_x + radius * angle.cos();
        let y = center_y + radius * angle.sin();

        let app = api_router(state.clone());
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/flag")
                    .header("content-type", "application/json")
                    .body(Body::from(format!(r#"{{"x": {}, "y": {}}}"#, x, y)))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    // Check final state
    let game = state.lock().unwrap();
    assert_eq!(game.flags.len(), 5);
    assert!(game.won);
    assert!(game.crystal_position.is_some());
}
