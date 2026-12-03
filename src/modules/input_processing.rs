use crate::{
    engine::{EngineModule, TickModule},
    game::GameState,
};

pub struct InputProcessingModule;

impl EngineModule for InputProcessingModule {
    fn name(&self) -> &str {
        "InputProcessingModule"
    }
}

impl TickModule for InputProcessingModule {
    fn tick(&mut self, _state: &mut GameState, _tick: u64) {}
}
