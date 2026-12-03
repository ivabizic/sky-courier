mod engine;
mod game;
mod modules;

use std::process::ExitCode;

use engine::{Engine, EngineConfig};
use game::GameState;
use modules::{GameLogicModule, InputProcessingModule};

fn main() -> ExitCode {
    let config = EngineConfig::default();

    let mut engine = Engine::new(config);
    engine.register_tick(Box::new(InputProcessingModule), 1);
    engine.register_tick(Box::new(GameLogicModule), 1);

    let mut state = GameState::default();
    engine.run(&mut state);
    ExitCode::SUCCESS
}