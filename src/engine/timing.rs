use std::time::Duration;

pub(super) fn interval(rate: u32) -> Duration {
    let nanos_per_second = 1_000_000_000_u64;
    let nanos_per_step = nanos_per_second.div_ceil(u64::from(rate));
    Duration::from_nanos(nanos_per_step)
}

pub(super) struct FixedStep {
    step: Duration,
    accumulator: Duration,
    max_ticks: u32,
}

impl FixedStep {
    pub(super) fn new(step: Duration, max_ticks: u32) -> Self {
        Self {
            step,
            accumulator: Duration::ZERO,
            max_ticks,
        }
    }

    pub(super) fn advance(&mut self, elapsed: Duration) -> u32 {
        self.accumulator = self.accumulator.saturating_add(elapsed);
        let mut ticks = 0;
        while self.accumulator >= self.step && ticks < self.max_ticks {
            self.accumulator -= self.step;
            ticks += 1;
        }

        // After a stall, keep just the part that is too short for another tick.
        if self.accumulator >= self.step {
            let remaining_nanos = self.accumulator.as_nanos() % self.step.as_nanos();
            self.accumulator = Duration::from_nanos(remaining_nanos as u64);
        }

        ticks
    }

    pub(super) fn until_next_tick(&self) -> Duration {
        self.step - self.accumulator
    }
}