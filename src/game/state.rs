/// GameState file, if we need to save any game-relevant variables, you can add them to the struct. :)

#[derive(Default)]
pub struct GameState {
    idk_you_can_add_any_relevant_variables: u64,
}

impl GameState {
    pub fn idk_you_can_add_any_relevant_variables(&self) -> u64 {
        self.idk_you_can_add_any_relevant_variables
    }

    pub fn set_idk_you_can_add_any_relevant_variables(&mut self, value: u64) {
        self.idk_you_can_add_any_relevant_variables = value;
    }
}
