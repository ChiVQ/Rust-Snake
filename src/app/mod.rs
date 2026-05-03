pub mod service;

use std::sync::Arc;

use tokio::sync::Mutex;

pub use service::GameService;

#[derive(Clone, Debug)]
pub struct AppState {
    pub game: Arc<Mutex<GameService>>,
}

impl AppState {
    pub fn new(service: GameService) -> Self {
        Self {
            game: Arc::new(Mutex::new(service)),
        }
    }
}
