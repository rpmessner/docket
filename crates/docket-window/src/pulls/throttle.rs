//! One quota across local checkouts. Only workers take the probe lock;
//! reading the deadline on the UI thread never waits for a gh process.
use docket_core::forge::refusal::{self, Refusal, Snapshot};
use jiff::Timestamp;
use std::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, Default)]
struct Budget {
    generation: u64,
    until: i64,
    reset: bool,
    delay: i64,
}

pub(super) struct RateLimit {
    budget: Mutex<Budget>,
    probe: Mutex<()>,
    /// Where refusals are logged; `None` logs nothing.
    journal: Option<std::path::PathBuf>,
}

impl Default for RateLimit {
    /// Tests log nowhere unless they name a folder with `journaling`.
    fn default() -> Self {
        Self {
            budget: Mutex::default(),
            probe: Mutex::default(),
            journal: if cfg!(test) {
                None
            } else {
                docket_platform::journal_dir().ok()
            },
        }
    }
}

impl RateLimit {
    #[cfg(test)]
    pub(super) fn journaling(dir: std::path::PathBuf) -> Self {
        Self {
            journal: Some(dir),
            ..Self::default()
        }
    }

    pub(super) fn journal(&self) -> Option<&std::path::Path> {
        self.journal.as_deref()
    }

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

    /// `lookup` reads the quota once, only for the attempt that opens a backoff
    /// window; `log` then records the refusal with that reading.
    pub(super) fn observe(
        &self,
        generation: u64,
        stderr: &[u8],
        lookup: impl FnOnce() -> Option<Snapshot>,
        log: impl FnOnce(&Refusal, Option<&Snapshot>),
    ) -> bool {
        let Some(refusal) = refusal::parse(stderr) else {
            return false;
        };
        let _probe = self
            .probe
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.budget().generation != generation {
            return true;
        }
        let snapshot = lookup();
        log(&refusal, snapshot.as_ref());
        let reset = if refusal.secondary {
            None
        } else {
            snapshot.and_then(|s| s.graphql_reset())
        };
        let now = Timestamp::now().as_second();
        let reset = reset.filter(|&s| s > now && s <= now.saturating_add(3600));
        let mut budget = self.budget();
        let delay = budget.delay.saturating_mul(2).clamp(60, 480);
        *budget = Budget {
            generation: generation.saturating_add(1),
            until: reset
                .unwrap_or_else(|| now.saturating_add(refusal.retry_after.unwrap_or(delay))),
            reset: reset.is_some(),
            delay,
        };
        true
    }
}
