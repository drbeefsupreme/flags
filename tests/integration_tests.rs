use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

use flags::api::{api_router, SharedState};
use flags::game::{GameState, MAX_FLAGS, NUM_FOCUS_POINTS};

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

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(state.flags.len(), 0);
    assert_eq!(state.focus_points.len(), NUM_FOCUS_POINTS);
    assert_eq!(state.crystals.len(), 0);
    assert!((state.cmi).abs() < 1e-10);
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

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let game_state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(game_state.flags.len(), 1);
}

#[tokio::test]
async fn test_update_flag_position() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Place a flag first
    {
        let mut game = state.lock().unwrap();
        game.place_flag(flags::geometry::Point::new(100.0, 100.0));
    }

    let app = api_router(state.clone());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/flag/update")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"index": 0, "x": 200, "y": 200}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let game = state.lock().unwrap();
    assert!((game.flags[0].x - 200.0).abs() < 1e-10);
    assert!((game.flags[0].y - 200.0).abs() < 1e-10);
}

#[tokio::test]
async fn test_remove_flag() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Place some flags
    {
        let mut game = state.lock().unwrap();
        game.place_flag(flags::geometry::Point::new(100.0, 100.0));
        game.place_flag(flags::geometry::Point::new(200.0, 100.0));
    }

    let app = api_router(state.clone());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/flag/remove")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"index": 0}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let game = state.lock().unwrap();
    assert_eq!(game.flags.len(), 1);
}

#[tokio::test]
async fn test_reset_game() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Place a flag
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

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let game_state: GameState = serde_json::from_slice(&body).unwrap();

    assert_eq!(game_state.flags.len(), 0);
    assert_eq!(game_state.focus_points.len(), NUM_FOCUS_POINTS);
}

#[tokio::test]
async fn test_tick_updates_focus_points() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Get initial focus point position
    let initial_pos = {
        let game = state.lock().unwrap();
        game.focus_points[0].position
    };

    let app = api_router(state.clone());

    // Call tick
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tick")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Focus point should have moved
    let game = state.lock().unwrap();
    let new_pos = game.focus_points[0].position;

    // Position should be different (focus points drift)
    assert!(
        (new_pos.x - initial_pos.x).abs() > 1e-10 || (new_pos.y - initial_pos.y).abs() > 1e-10
    );
}

#[tokio::test]
async fn test_toggle_debug() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    assert!(!state.lock().unwrap().debug_mode);

    let app = api_router(state.clone());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/debug")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(state.lock().unwrap().debug_mode);
}

#[tokio::test]
async fn test_max_flags_enforced() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Place MAX_FLAGS flags
    {
        let mut game = state.lock().unwrap();
        for i in 0..MAX_FLAGS {
            game.place_flag(flags::geometry::Point::new((i * 30) as f64, 100.0));
        }
    }

    assert_eq!(state.lock().unwrap().flags.len(), MAX_FLAGS);

    let app = api_router(state.clone());

    // Try to place one more
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/flag")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"x": 100, "y": 200}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Should still be at MAX_FLAGS
    assert_eq!(state.lock().unwrap().flags.len(), MAX_FLAGS);
}

#[tokio::test]
async fn test_crystal_creation_via_api() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Position a focus point at a known location
    {
        let mut game = state.lock().unwrap();
        game.focus_points[0].position = flags::geometry::Point::new(300.0, 300.0);
        game.focus_points[0].captured = false;
    }

    // Place 5 flags in a small pentagon around that position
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

    // Check that a crystal was created
    let game = state.lock().unwrap();
    assert_eq!(game.flags.len(), 5);
    assert_eq!(game.crystals.len(), 1);
    assert!(game.cmi > 0.0);
    assert!(game.focus_points[0].captured);
}

#[tokio::test]
async fn test_crystal_removed_when_flag_removed() {
    let state: SharedState = Arc::new(Mutex::new(GameState::new()));

    // Position a focus point
    {
        let mut game = state.lock().unwrap();
        game.focus_points[0].position = flags::geometry::Point::new(300.0, 300.0);
        game.focus_points[0].captured = false;
    }

    // Create a pentagon
    let center_x = 300.0;
    let center_y = 300.0;
    let radius = 70.0;

    {
        let mut game = state.lock().unwrap();
        for i in 0..5 {
            let angle =
                std::f64::consts::FRAC_PI_2 + (2.0 * std::f64::consts::PI * i as f64) / 5.0;
            let x = center_x + radius * angle.cos();
            let y = center_y + radius * angle.sin();
            game.place_flag(flags::geometry::Point::new(x, y));
        }
    }

    // Verify crystal exists
    assert_eq!(state.lock().unwrap().crystals.len(), 1);

    // Remove a flag
    let app = api_router(state.clone());
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/flag/remove")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"index": 0}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    // Crystal should be gone
    let game = state.lock().unwrap();
    assert_eq!(game.crystals.len(), 0);
    assert!(!game.focus_points[0].captured);
}
