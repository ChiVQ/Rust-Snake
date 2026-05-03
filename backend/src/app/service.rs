use crate::game::{engine::GameEngine, snake::Direction, state::GameState};

#[derive(Debug, Default)]
pub struct GameService {
    engine: GameEngine,
}

impl GameService {
    pub fn state(&self) -> GameState {
        self.engine.state().clone()
    }

    pub fn start(&mut self) -> GameState {
        self.engine.start().clone()
    }

    pub fn restart(&mut self) -> GameState {
        self.engine.restart().clone()
    }

    pub fn input(&mut self, direction: Direction) -> GameState {
        self.engine.queue_direction(direction);
        self.engine.state().clone()
    }

    pub fn tick(&mut self) -> GameState {
        self.engine.tick().clone()
    }
}
