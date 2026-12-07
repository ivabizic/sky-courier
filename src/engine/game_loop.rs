use std::time::Duration;

use crate::game::GameState;

use super::{TickModule, timing::FixedStep};

struct ScheduledTickModule {
    module: Box<dyn TickModule>,
    every: u64,
}

pub(super) struct GameLoop {
    timing: FixedStep,
    tick: u64,
    modules: Vec<ScheduledTickModule>,
}

impl GameLoop {
    pub(super) fn new(step: Duration, max_ticks: u32) -> Self {
        Self {
            timing: FixedStep::new(step, max_ticks),
            tick: 0,
            modules: Vec::new(),
        }
    }

    pub(super) fn register(&mut self, module: Box<dyn TickModule>, every: u64) {
        assert!(every > 0, "has to be bigger 0");
        self.modules.push(ScheduledTickModule { module, every });
    }

    pub(super) fn initialize(&mut self) {
        for entry in &mut self.modules {
            println!("Initialize {}", entry.module.name());
            entry.module.initialize();
        }
    }

    pub(super) fn shutdown(&mut self) {
        for entry in self.modules.iter_mut().rev() {
            println!("Shutdown {}", entry.module.name());
            entry.module.shutdown();
        }
    }

    pub(super) fn advance(&mut self, elapsed: Duration, state: &mut GameState, tick_limit: u64) {
        let due = self.timing.advance(elapsed);
        for _ in 0..due {
            if self.tick >= tick_limit {
                break;
            }
            self.tick += 1;
            for entry in &mut self.modules {
                if self.tick.is_multiple_of(entry.every) {
                    entry.module.tick(state, self.tick);
                }
            }
        }
    }

    pub(super) fn tick(&self) -> u64 {
        self.tick
    }

    pub(super) fn until_next_tick(&self) -> Duration {
        self.timing.until_next_tick()
    }
}
