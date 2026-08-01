use std::time::{Duration, Instant};

use crate::config::model::ReconnectConfig;

#[derive(Debug, Clone, PartialEq)]
pub struct ReconnectPlan {
    enabled: bool,
    max_attempts: Option<u32>,
    initial_delay: Duration,
    max_delay: Duration,
    backoff_multiplier: f32,
}

impl ReconnectPlan {
    pub fn from_config(config: &ReconnectConfig) -> Self {
        Self {
            enabled: config.enabled,
            max_attempts: config.max_attempts,
            initial_delay: Duration::from_millis(config.initial_delay_ms),
            max_delay: Duration::from_millis(config.max_delay_ms),
            backoff_multiplier: config.backoff_multiplier.max(1.0),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn max_attempts(&self) -> Option<u32> {
        self.max_attempts
    }

    fn delay_for_attempt(&self, attempt: u32) -> Duration {
        let exponent = attempt.saturating_sub(1) as i32;
        let multiplier = self.backoff_multiplier.powi(exponent);
        let delay_ms = (self.initial_delay.as_millis() as f64 * f64::from(multiplier))
            .round()
            .min(self.max_delay.as_millis() as f64) as u64;

        Duration::from_millis(delay_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectAttempt {
    attempt: u32,
    due_at: Instant,
    delay: Duration,
}

impl ReconnectAttempt {
    pub fn attempt(self) -> u32 {
        self.attempt
    }

    #[cfg(test)]
    pub fn delay(self) -> Duration {
        self.delay
    }

    pub fn remaining(self, now: Instant) -> Duration {
        self.due_at.saturating_duration_since(now)
    }

    pub fn ready(self, now: Instant) -> bool {
        now >= self.due_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconnectDecision {
    Disabled,
    Exhausted,
    Scheduled(ReconnectAttempt),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReconnectScheduler {
    plan: ReconnectPlan,
    attempts_scheduled: u32,
}

impl ReconnectScheduler {
    pub fn new(config: &ReconnectConfig) -> Self {
        Self {
            plan: ReconnectPlan::from_config(config),
            attempts_scheduled: 0,
        }
    }

    pub fn reset(&mut self) {
        self.attempts_scheduled = 0;
    }

    pub fn schedule_next(&mut self, now: Instant) -> ReconnectDecision {
        if !self.plan.enabled() {
            return ReconnectDecision::Disabled;
        }

        let next_attempt = self.attempts_scheduled.saturating_add(1);

        if let Some(max_attempts) = self.plan.max_attempts()
            && next_attempt > max_attempts
        {
            return ReconnectDecision::Exhausted;
        }

        let delay = self.plan.delay_for_attempt(next_attempt);
        self.attempts_scheduled = next_attempt;

        ReconnectDecision::Scheduled(ReconnectAttempt {
            attempt: next_attempt,
            due_at: now + delay,
            delay,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::config::model::ReconnectConfig;

    use super::{ReconnectDecision, ReconnectScheduler};

    #[test]
    fn schedules_backoff_until_max_attempts() {
        let config = ReconnectConfig {
            enabled: true,
            max_attempts: Some(2),
            initial_delay_ms: 100,
            max_delay_ms: 1_000,
            backoff_multiplier: 2.0,
        };
        let now = Instant::now();
        let mut scheduler = ReconnectScheduler::new(&config);

        let first = scheduler.schedule_next(now);
        let second = scheduler.schedule_next(now);
        let third = scheduler.schedule_next(now);

        assert!(
            matches!(first, ReconnectDecision::Scheduled(attempt) if attempt.attempt() == 1 && attempt.delay() == Duration::from_millis(100))
        );
        assert!(
            matches!(second, ReconnectDecision::Scheduled(attempt) if attempt.attempt() == 2 && attempt.delay() == Duration::from_millis(200))
        );
        assert_eq!(third, ReconnectDecision::Exhausted);
    }

    #[test]
    fn disabled_policy_does_not_schedule() {
        let config = ReconnectConfig::default();
        let mut scheduler = ReconnectScheduler::new(&config);

        assert_eq!(
            scheduler.schedule_next(Instant::now()),
            ReconnectDecision::Disabled
        );
    }
}
