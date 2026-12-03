pub struct EngineConfig {
    pub ticks_per_second: u32,
    pub max_ticks_per_iteration: u32,
    pub stop_after_ticks: u64,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            ticks_per_second: 60,
            max_ticks_per_iteration: 5,
            stop_after_ticks: 120,
        }
    }
}
