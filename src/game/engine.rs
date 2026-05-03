use super::{
    board::{Board, Point},
    snake::{Direction, Snake},
    state::{GameState, GameStatus},
};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_BOARD_WIDTH: i32 = 20;
pub const DEFAULT_BOARD_HEIGHT: i32 = 20;

#[derive(Debug, Clone)]
pub struct GameEngine {
    state: GameState,
    pending_direction: Option<Direction>,
    spawn_seed: u64,
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new(Board::new(DEFAULT_BOARD_WIDTH, DEFAULT_BOARD_HEIGHT))
    }
}

impl GameEngine {
    pub fn new(board: Board) -> Self {
        let mut engine = Self {
            state: Self::build_state(board, GameStatus::Ready),
            pending_direction: None,
            spawn_seed: initial_spawn_seed(board),
        };

        let occupied = engine.state.snake.body.clone();
        engine.state.food = engine.next_food_position(&occupied);
        engine
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn start(&mut self) -> &GameState {
        self.reset_running()
    }

    pub fn restart(&mut self) -> &GameState {
        self.reset_running()
    }

    pub fn queue_direction(&mut self, direction: Direction) {
        if self.state.status != GameStatus::Running {
            return;
        }

        if !direction.is_opposite(self.state.snake.direction) {
            self.pending_direction = Some(direction);
        }
    }

    pub fn tick(&mut self) -> &GameState {
        if self.state.status != GameStatus::Running {
            return &self.state;
        }

        let next_direction = self
            .pending_direction
            .filter(|direction| !direction.is_opposite(self.state.snake.direction))
            .unwrap_or(self.state.snake.direction);

        let current_head = self.state.snake.head();
        let delta = next_direction.delta();
        let next_head = Point::new(current_head.x + delta.x, current_head.y + delta.y);

        if !self.state.board.contains(next_head) {
            self.state.status = GameStatus::GameOver;
            self.pending_direction = None;
            return &self.state;
        }

        let ate_food = self.state.food == Some(next_head);
        let mut next_body = self.state.snake.body.clone();
        next_body.insert(0, next_head);

        if !ate_food {
            next_body.pop();
        }

        if next_body[1..].contains(&next_head) {
            self.state.snake.body = next_body;
            self.state.snake.direction = next_direction;
            self.state.status = GameStatus::GameOver;
            self.pending_direction = None;
            return &self.state;
        }

        self.state.snake.body = next_body;
        self.state.snake.direction = next_direction;

        if ate_food {
            self.state.score += 1;
            let occupied = self.state.snake.body.clone();
            self.state.food = self.next_food_position(&occupied);

            if self.state.food.is_none() {
                self.state.status = GameStatus::GameOver;
            }
        }

        self.pending_direction = None;
        &self.state
    }

    fn reset_running(&mut self) -> &GameState {
        let board = self.state.board;
        self.state = Self::build_state(board, GameStatus::Running);
        self.pending_direction = None;
        let occupied = self.state.snake.body.clone();
        self.state.food = self.next_food_position(&occupied);
        &self.state
    }

    fn build_state(board: Board, status: GameStatus) -> GameState {
        let head_x = (board.width / 2).max(2);
        let center_y = board.height / 2;
        let snake = Snake::new(
            vec![
                Point::new(head_x, center_y),
                Point::new(head_x - 1, center_y),
                Point::new(head_x - 2, center_y),
            ],
            Direction::Right,
        );

        GameState {
            board,
            snake,
            food: None,
            score: 0,
            status,
        }
    }

    fn next_food_position(&mut self, occupied: &[Point]) -> Option<Point> {
        let mut free_cells = Vec::new();

        for y in 0..self.state.board.height {
            for x in 0..self.state.board.width {
                let point = Point::new(x, y);
                if !occupied.contains(&point) {
                    free_cells.push(point);
                }
            }
        }

        if free_cells.is_empty() {
            return None;
        }

        let index = self.next_spawn_index(free_cells.len());
        Some(free_cells[index])
    }

    fn next_spawn_index(&mut self, len: usize) -> usize {
        self.spawn_seed = self
            .spawn_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);

        ((self.spawn_seed >> 32) as usize) % len
    }
}

fn initial_spawn_seed(board: Board) -> u64 {
    let time_seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0);

    time_seed ^ ((board.width as u64) << 32) ^ (board.height as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_moves_forward() {
        let mut engine = GameEngine::default();
        engine.start();

        let start_head = engine.state().snake.head();

        engine.tick();

        assert_eq!(
            engine.state().snake.head(),
            Point::new(start_head.x + 1, start_head.y)
        );
        assert_eq!(engine.state().snake.direction, Direction::Right);
    }

    #[test]
    fn snake_rejects_reverse_direction() {
        let mut engine = GameEngine::default();
        engine.start();

        engine.queue_direction(Direction::Left);
        engine.tick();

        assert_eq!(engine.state().snake.direction, Direction::Right);
    }

    #[test]
    fn wall_collision_ends_game() {
        let mut engine = GameEngine::new(Board::new(5, 5));
        engine.start();
        engine.state.snake.body = vec![Point::new(4, 2), Point::new(3, 2), Point::new(2, 2)];
        engine.state.snake.direction = Direction::Right;
        engine.state.food = Some(Point::new(0, 0));

        engine.tick();

        assert_eq!(engine.state().status, GameStatus::GameOver);
    }

    #[test]
    fn eating_food_grows_the_snake() {
        let mut engine = GameEngine::default();
        engine.start();

        let head = engine.state().snake.head();
        let original_length = engine.state().snake.body.len();
        engine.state.food = Some(Point::new(head.x + 1, head.y));

        engine.tick();

        assert_eq!(engine.state().score, 1);
        assert_eq!(engine.state().snake.body.len(), original_length + 1);
        assert_ne!(engine.state().food, Some(Point::new(head.x + 1, head.y)));
    }

    #[test]
    fn food_never_spawns_on_snake_body() {
        let mut engine = GameEngine::new(Board::new(5, 5));
        let occupied = vec![
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(2, 0),
            Point::new(3, 0),
            Point::new(4, 0),
            Point::new(0, 1),
            Point::new(1, 1),
            Point::new(2, 1),
        ];

        let food = engine
            .next_food_position(&occupied)
            .expect("expected a free cell");

        assert!(!occupied.contains(&food));
    }

    #[test]
    fn food_spawn_is_not_locked_to_first_free_cell() {
        let mut engine = GameEngine::new(Board::new(5, 5));
        engine.spawn_seed = 1;
        let occupied = vec![Point::new(2, 2), Point::new(2, 3), Point::new(2, 4)];
        let first_free_cell = Point::new(0, 0);

        let food = engine
            .next_food_position(&occupied)
            .expect("expected a free cell");

        assert!(!occupied.contains(&food));
        assert_ne!(food, first_free_cell);
    }

    #[test]
    fn restart_resets_score_and_status() {
        let mut engine = GameEngine::default();
        engine.start();
        engine.state.score = 4;
        engine.state.status = GameStatus::GameOver;

        engine.restart();

        assert_eq!(engine.state().score, 0);
        assert_eq!(engine.state().status, GameStatus::Running);
        assert_eq!(engine.state().snake.direction, Direction::Right);
        assert!(engine.state().food.is_some());
    }
}
