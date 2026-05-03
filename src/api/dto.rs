use serde::{Deserialize, Serialize};

use crate::game::{
    board::{Board, Point},
    snake::Direction,
    state::{GameState, GameStatus},
};

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct InputRequest {
    pub direction: DirectionRequest,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectionRequest {
    Up,
    Down,
    Left,
    Right,
}

impl From<DirectionRequest> for Direction {
    fn from(value: DirectionRequest) -> Self {
        match value {
            DirectionRequest::Up => Self::Up,
            DirectionRequest::Down => Self::Down,
            DirectionRequest::Left => Self::Left,
            DirectionRequest::Right => Self::Right,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct GameStateResponse {
    pub board: BoardResponse,
    pub snake: Vec<PointResponse>,
    pub food: Option<PointResponse>,
    pub score: u32,
    pub status: GameStatusResponse,
}

impl From<&GameState> for GameStateResponse {
    fn from(value: &GameState) -> Self {
        Self {
            board: BoardResponse::from(value.board),
            snake: value
                .snake
                .body
                .iter()
                .copied()
                .map(PointResponse::from)
                .collect(),
            food: value.food.map(PointResponse::from),
            score: value.score,
            status: GameStatusResponse::from(value.status),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct BoardResponse {
    pub width: i32,
    pub height: i32,
}

impl From<Board> for BoardResponse {
    fn from(value: Board) -> Self {
        Self {
            width: value.width,
            height: value.height,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PointResponse {
    pub x: i32,
    pub y: i32,
}

impl From<Point> for PointResponse {
    fn from(value: Point) -> Self {
        Self {
            x: value.x,
            y: value.y,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatusResponse {
    Ready,
    Running,
    GameOver,
}

impl From<GameStatus> for GameStatusResponse {
    fn from(value: GameStatus) -> Self {
        match value {
            GameStatus::Ready => Self::Ready,
            GameStatus::Running => Self::Running,
            GameStatus::GameOver => Self::GameOver,
        }
    }
}
