use crate::{
    engine::{EngineModule, TickModule},
    game::GameState,
};

pub struct GameLogicModule;

impl EngineModule for GameLogicModule {
    fn name(&self) -> &str {
        "GameLogicModule"
    }
}

impl TickModule for GameLogicModule {
    fn tick(&mut self, state: &mut GameState, _tick: u64) {
        let value = state.idk_you_can_add_any_relevant_variables();
        state.set_idk_you_can_add_any_relevant_variables(value.saturating_add(1));
    }
}
