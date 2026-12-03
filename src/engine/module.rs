use crate::game::GameState;

pub trait EngineModule {
    fn name(&self) -> &str;
    fn initialize(&mut self) {}
    fn shutdown(&mut self) {}
}

pub trait TickModule: EngineModule {
    fn tick(&mut self, state: &mut GameState, tick: u64);
}
