use std::thread;
use std::time::{Duration, Instant};

use crate::engine::timing::interval;
use crate::game::GameState;

use super::{EngineConfig, TickModule, game_loop::GameLoop};

pub struct Engine {
    game_loop: GameLoop,
    stop_after_ticks: u64,
}

impl Engine {
    pub fn new(config: EngineConfig) -> Self {
        let tick_duration = interval(config.ticks_per_second);
        Self {
            game_loop: GameLoop::new(tick_duration, config.max_ticks_per_iteration),
            stop_after_ticks: config.stop_after_ticks,
        }
    }

    // We can register TickModules here. Basically a TickModule needs to have
    // the TickModule trait and runs "every: u64" ticks.
    pub fn register_tick(&mut self, module: Box<dyn TickModule>, every: u64) {
        self.game_loop.register(module, every);
    }

    // Initializes the tick modules and runs the game loop until the tick limit
    pub fn run(mut self, state: &mut GameState) {
        self.game_loop.initialize();

        let start = Instant::now();
        let mut previous_update = Duration::ZERO;
        loop {
            let now = start.elapsed();
            let elapsed = now - previous_update;
            previous_update = now;
            self.game_loop
                .advance(elapsed, state, self.stop_after_ticks);

            if self.game_loop.tick() == self.stop_after_ticks {
                break;
            }

            let next_tick_at = now + self.game_loop.until_next_tick();
            // Read the clock again because running the tick modules takes time
            let wait = next_tick_at.saturating_sub(start.elapsed());
            if !wait.is_zero() {
                thread::sleep(wait);
            }
        }

        self.game_loop.shutdown();
    }
}
