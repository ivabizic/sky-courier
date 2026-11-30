use std::num::NonZeroU32;

pub struct EngineConfig {
    pub ticks_per_second: NonZeroU32,
    pub frames_per_second: NonZeroU32,
    pub max_ticks_per_iteration: NonZeroU32,
    pub stop_after_ticks: u64,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            ticks_per_second: NonZeroU32::new(60).unwrap(),
            frames_per_second: NonZeroU32::new(30).unwrap(),
            max_ticks_per_iteration: NonZeroU32::new(5).unwrap(),
            stop_after_ticks: 120,
        }
    }
}
