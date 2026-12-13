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
    pub fn on_piece_moved(&mut self, is_piece_at_bottom: bool) {
        if !is_piece_at_bottom {
            self.reset_count = 0;
            self.timer.reset();
        } else if self.reset_count < MAX_LOCK_TIMER_RESETS && !self.is_finished() {
            self.reset_count += 1;
            self.timer.reset();
        }
    }

    pub fn on_new_piece(&mut self) {
        self.reset_count = 0;
        self.timer.reset();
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::features::piece::lock::{LockTimer, lock_timer::MAX_LOCK_TIMER_RESETS};

    #[test]
    fn is_finished() {
        let mut timer = LockTimer::default();

        assert!(!timer.is_finished());
        timer.tick(Duration::from_secs_f32(0.2));
        assert!(!timer.is_finished());

        timer.tick(Duration::from_secs_f32(0.5));
        assert!(timer.is_finished());
    }

    #[test]
    fn reset() {
        let mut timer = LockTimer::default();

        assert!(!timer.is_finished());
        timer.tick(Duration::from_secs_f32(0.3));
        assert!(!timer.is_finished());

        timer.on_piece_moved(false);

        timer.tick(Duration::from_secs_f32(0.3));
        assert!(!timer.is_finished());
    }

    #[test]
    fn reset_count_on_fall() {
        let mut timer = LockTimer::default();

        for _ in 0..MAX_LOCK_TIMER_RESETS {
            timer.tick(Duration::from_secs_f32(0.3));
            assert!(!timer.is_finished());
            timer.on_piece_moved(false);
            assert!(!timer.is_finished());
        }

        timer.tick(Duration::from_secs_f32(0.3));
        timer.on_piece_moved(false);
        assert!(!timer.is_finished());
    }

    #[test]
    fn reset_count_on_bottom() {
        let mut timer = LockTimer::default();

        for _ in 0..MAX_LOCK_TIMER_RESETS {
            timer.tick(Duration::from_secs_f32(0.3));
            assert!(!timer.is_finished());
            timer.on_piece_moved(true);
            assert!(!timer.is_finished());
        }

        timer.tick(Duration::from_secs_f32(0.3));
        timer.on_piece_moved(true);
        timer.tick(Duration::from_secs_f32(0.3));
        assert!(timer.is_finished());
    }

    #[test]
    fn finish() {
        let mut timer = LockTimer::default();

        timer.finish();
        assert!(timer.is_finished());
        timer.on_piece_moved(true);
        assert!(timer.is_finished());

        timer.on_new_piece();
        assert!(!timer.is_finished());
    }
}
