use super::images::Failure;
use docket_core::design_review::Capture;
use std::sync::Arc;

docket_fsm::machine! {
    states { Checking, Replace, Retry, Missing, Trying, Passed, Setup }
    events { Loaded, Invalid, DownloadFailed, LocalMissing, SetupFailed, Click }
    effects { Fetch }
    refusals { Stale, Disabled }
    transitions {
        Checking | Trying + Loaded => Passed / [];
        Checking | Trying + Invalid => Replace / [];
        Checking | Trying + DownloadFailed => Retry / [];
        Checking | Trying + LocalMissing => Missing / [];
        Checking | Trying + SetupFailed => Setup / [];
        Retry | Missing + Click => Trying / [Fetch];
    }
    refuse {
        Checking | Trying | Passed | Replace | Setup + Click => Disabled;
        Replace | Retry | Missing | Passed | Setup + Loaded => Stale;
        Replace | Retry | Missing | Passed | Setup + Invalid => Stale;
        Replace | Retry | Missing | Passed | Setup + DownloadFailed => Stale;
        Replace | Retry | Missing | Passed | Setup + LocalMissing => Stale;
        Replace | Retry | Missing | Passed | Setup + SetupFailed => Stale;
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(in crate::pulls) struct Picture {
    pub(in crate::pulls) capture: Capture,
    pub(in crate::pulls) state: State,
    pub(in crate::pulls) reason: String,
    attempt: Arc<()>,
}

pub(in crate::pulls) fn record_prefix(capture: &Capture) -> String {
    format!("{} {}: ", capture.key, capture.side)
}

impl Picture {
    pub(super) fn check(capture: &Capture, result: Result<(), Failure>) -> Self {
        let mut picture = Self {
            capture: capture.clone(),
            state: State::Checking,
            reason: String::new(),
            attempt: Arc::new(()),
        };
        picture.finish(result);
        picture
    }

    pub(super) fn retry(&mut self) -> Option<Arc<()>> {
        let Ok(next) = step(self.state, Event::Click) else {
            return None;
        };
        self.state = next.to;
        self.attempt = Arc::new(());
        next.effects
            .contains(&Effect::Fetch)
            .then(|| Arc::clone(&self.attempt))
    }

    pub(super) fn complete(&mut self, attempt: &Arc<()>, result: Result<(), Failure>) -> bool {
        Arc::ptr_eq(attempt, &self.attempt) && self.finish(result)
    }

    fn finish(&mut self, result: Result<(), Failure>) -> bool {
        let (event, reason) = match result {
            Ok(()) => (Event::Loaded, String::new()),
            Err(Failure::Download(_)) => (Event::DownloadFailed, "Download failed.".into()),
            Err(Failure::LocalMissing(path)) => (
                Event::LocalMissing,
                format!(
                    "Missing on this machine: {path}. Local pictures are never uploaded — recapture or restore the file, then check again."
                ),
            ),
            Err(Failure::Setup(message)) => (Event::SetupFailed, format!("{message}.")),
            Err(Failure::Replace(_, reason)) => (Event::Invalid, reason),
        };
        let Ok(next) = step(self.state, event) else {
            return false;
        };
        self.state = next.to;
        self.reason = reason;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_retry_fetches_and_only_the_current_attempt_can_finish() {
        for row in TABLE {
            for &state in row.from {
                assert_eq!(
                    step(state, row.event).is_ok_and(|s| s.effects.contains(&Effect::Fetch)),
                    matches!(state, State::Retry | State::Missing) && row.event == Event::Click
                );
            }
        }
        let failed = || Err(Failure::Download("GitHub timed out"));
        let mut p = Picture::check(
            &Capture {
                key: "a/b".into(),
                side: "Before",
                url: String::new(),
            },
            failed(),
        );
        let first = p.retry().unwrap();
        assert_eq!(p.state, State::Trying);
        assert!(p.retry().is_none());
        assert!(p.complete(&first, failed()));
        let second = p.retry().unwrap();
        assert!(!p.complete(&first, Ok(())));
        assert_eq!(p.state, State::Trying);
        assert!(p.complete(&second, Ok(())));
        assert_eq!(p.state, State::Passed);
    }
}
