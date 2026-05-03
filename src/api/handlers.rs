use axum::{Json, extract::State};

use crate::app::AppState;

use super::dto::{GameStateResponse, HealthResponse, InputRequest};

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub async fn start_game(State(state): State<AppState>) -> Json<GameStateResponse> {
    let mut game = state.game.lock().await;
    let snapshot = game.start();
    Json(GameStateResponse::from(&snapshot))
}

pub async fn get_state(State(state): State<AppState>) -> Json<GameStateResponse> {
    let game = state.game.lock().await;
    let snapshot = game.state();
    Json(GameStateResponse::from(&snapshot))
}

pub async fn input_direction(
    State(state): State<AppState>,
    Json(payload): Json<InputRequest>,
) -> Json<GameStateResponse> {
    let mut game = state.game.lock().await;
    let snapshot = game.input(payload.direction.into());
    Json(GameStateResponse::from(&snapshot))
}

pub async fn tick_game(State(state): State<AppState>) -> Json<GameStateResponse> {
    let mut game = state.game.lock().await;
    let snapshot = game.tick();
    Json(GameStateResponse::from(&snapshot))
}

pub async fn restart_game(State(state): State<AppState>) -> Json<GameStateResponse> {
    let mut game = state.game.lock().await;
    let snapshot = game.restart();
    Json(GameStateResponse::from(&snapshot))
}
