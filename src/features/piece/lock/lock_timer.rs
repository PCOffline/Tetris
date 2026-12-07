use bevy::prelude::*;
use std::time::Duration;

const MAX_LOCK_TIMER_RESETS: u8 = 6;

#[derive(Resource)]
pub struct LockTimer {
    timer: Timer,
    reset_count: u8,
}

impl Default for LockTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.5, TimerMode::Once),
            reset_count: 0,
        }
    }
}

impl LockTimer {
    pub fn reset(&mut self, is_piece_at_bottom: bool) {
        if !is_piece_at_bottom {
            self.reset_count = 0;
            self.timer.reset();
        } else if self.reset_count < MAX_LOCK_TIMER_RESETS {
            self.reset_count += 1;
            self.timer.reset();
        }
    }

    pub fn is_finished(&self) -> bool {
        self.timer.is_finished()
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finish(&mut self) {
        self.timer.finish();
        self.reset_count = 0;
    }
}
