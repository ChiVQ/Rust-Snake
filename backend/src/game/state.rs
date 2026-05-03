use super::{
    board::{Board, Point},
    snake::Snake,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Ready,
    Running,
    GameOver,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    pub board: Board,
    pub snake: Snake,
    pub food: Option<Point>,
    pub score: u32,
    pub status: GameStatus,
}
