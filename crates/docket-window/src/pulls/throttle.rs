//! One quota across local checkouts. Only workers take the probe lock;
//! reading the deadline on the UI thread never waits for a gh process.
use jiff::Timestamp;
use std::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, Default)]
struct Budget {
    generation: u64,
    until: i64,
    reset: bool,
    delay: i64,
}

#[derive(Default)]
pub(super) struct RateLimit {
    budget: Mutex<Budget>,
    probe: Mutex<()>,
}

impl RateLimit {
    fn budget(&self) -> MutexGuard<'_, Budget> {
        self.budget
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn active(&self, now: Timestamp) -> bool {
        self.budget().until > now.as_second()
    }

    pub(super) fn reset(&self) -> Option<Timestamp> {
        let budget = self.budget();
        if !budget.reset || budget.until <= Timestamp::now().as_second() {
            return None;
        }
        let Ok(reset) = Timestamp::from_second(budget.until) else {
            return None;
        };
        Some(reset)
    }

    pub(super) fn begin(&self, manual: bool) -> Option<u64> {
        let budget = self.budget();
        (manual || budget.until <= Timestamp::now().as_second()).then_some(budget.generation)
    }

    pub(super) fn success(&self, generation: u64) {
        let mut budget = self.budget();
        // A reader started before another checkout was throttled cannot clear it.
        if generation == budget.generation {
            *budget = Budget {
                generation,
                ..Budget::default()
            };
        }
    }

    pub(super) fn observe(
        &self,
        generation: u64,
        stderr: &[u8],
        lookup: impl FnOnce() -> Option<i64>,
    ) -> bool {
        let Ok(reason) = std::str::from_utf8(stderr) else {
            return false;
        };
        let reason = reason.to_ascii_lowercase();
        let Some(message) = reason.lines().find_map(|line| {
            let line = line
                .trim()
                .trim_start_matches("gh: ")
                .trim_start_matches("graphql: ")
                .trim_start_matches("http 403: ")
                .trim_start_matches("http 429: ");
            [
                "you have exceeded a secondary rate limit",
                "exceeded a secondary rate limit",
                "secondary rate limit exceeded",
                "api rate limit exceeded",
                "api rate limit already exceeded",
            ]
            .iter()
            .find(|prefix| line.starts_with(**prefix))
            .copied()
        }) else {
            return false;
        };
        let retry = reason.lines().find_map(|line| {
            let (_, value) = line.split_once("retry-after:")?;
            let Ok(seconds) = value.trim().parse::<i64>() else {
                return None;
            };
            (seconds > 0).then_some(seconds)
        });
        let _probe = self
            .probe
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.budget().generation != generation {
            return true;
        }
        let reset = if message.contains("secondary") {
            None
        } else {
            lookup()
        };
        let now = Timestamp::now().as_second();
        let reset = reset.filter(|&s| s > now && s <= now.saturating_add(3600));
        let mut budget = self.budget();
        let delay = budget.delay.saturating_mul(2).clamp(60, 480);
        *budget = Budget {
            generation: generation.saturating_add(1),
            until: reset.unwrap_or_else(|| now.saturating_add(retry.unwrap_or(delay))),
            reset: reset.is_some(),
            delay,
        };
        true
    }
}
