pub mod dto;
pub mod handlers;

use axum::{
    Router,
    routing::{get, post},
};

use crate::app::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(handlers::health))
        .route("/api/game/start", post(handlers::start_game))
        .route("/api/game/state", get(handlers::get_state))
        .route("/api/game/input", post(handlers::input_direction))
        .route("/api/game/tick", post(handlers::tick_game))
        .route("/api/game/restart", post(handlers::restart_game))
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use crate::app::GameService;

    use super::*;

    #[tokio::test]
    async fn health_endpoint_returns_ok() {
        let app = router().with_state(AppState::new(GameService::default()));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json = String::from_utf8(body.to_vec()).unwrap();
        assert!(json.contains("\"status\":\"ok\""));
    }

    #[tokio::test]
    async fn game_start_and_state_endpoints_return_running_game() {
        let app = router().with_state(AppState::new(GameService::default()));

        let start_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/game/start")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(start_response.status(), StatusCode::OK);

        let state_response = app
            .oneshot(
                Request::builder()
                    .uri("/api/game/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(state_response.status(), StatusCode::OK);

        let body = to_bytes(state_response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json = String::from_utf8(body.to_vec()).unwrap();
        assert!(json.contains("\"status\":\"running\""));
        assert!(json.contains("\"score\":0"));
    }
}
