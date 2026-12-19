//! Machine-bar update pill state machine, status reader, and relaunch handoff.
mod session;
mod view;

pub(crate) use session::RelaunchSession;

use crate::Shell;
use gpui::{AppContext, Context};
use serde::Deserialize;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::SystemTime,
};

const STATUS_FILE: &str = "schedule-status.json";
const STATUS_LIMIT: u64 = 64 * 1024;
const SECONDS_PER_DAY: u64 = 86_400;
pub(crate) const AGED_DAYS: u64 = 2;
pub(crate) const URGENT_DAYS: u64 = 7;

docket_fsm::machine! {
    states { None, Fresh, Aged, Urgent, Saving, Relaunching, Failed }
    events { ReadyFresh, ReadyAged, ReadyUrgent, Click, Busy, Fail, Clear }
    effects { Show, SaveAndRelaunch, Clear }
    refusals { Ignored }
    transitions {
        None | Fresh | Aged | Urgent | Saving | Failed + ReadyFresh => Fresh / [Show];
        None | Fresh | Aged | Urgent | Saving | Failed + ReadyAged => Aged / [Show];
        None | Fresh | Aged | Urgent | Saving | Failed + ReadyUrgent => Urgent / [Show];

        Fresh | Aged | Urgent + Click => Relaunching / [SaveAndRelaunch];
        Fresh | Aged | Urgent | Relaunching + Busy => Saving / [Show];

        None | Fresh | Aged | Urgent | Saving | Relaunching | Failed + Fail => Failed / [Show];
        None | Fresh | Aged | Urgent | Saving | Relaunching | Failed + Clear => None / [Clear];
    }
    refuse {
        None | Saving | Relaunching | Failed + Click => Ignored;
        None | Saving | Failed + Busy => Ignored;
        Relaunching + ReadyFresh => Ignored;
        Relaunching + ReadyAged => Ignored;
        Relaunching + ReadyUrgent => Ignored;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Observed {
    #[default]
    None,
    Ready {
        revision: String,
        ready_since: u64,
    },
    Failed {
        stage: Option<String>,
    },
}

#[derive(Deserialize)]
struct StatusFile {
    version: u8,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    candidate: Option<String>,
    #[serde(default)]
    revision: Option<String>,
    #[serde(default)]
    ready_since: Option<u64>,
    #[serde(default)]
    failure_stage: Option<String>,
}

#[derive(Deserialize)]
struct CandidateReceipt {
    target: CandidateTarget,
}

#[derive(Deserialize)]
struct CandidateTarget {
    revision: String,
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha != "0000000000000000000000000000000000000000"
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn valid_candidate(name: &str) -> bool {
    let Some(hex) = name.strip_prefix("build-") else {
        return false;
    };
    hex.len() == 32
        && hex
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn regular_file(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_file())
}

fn real_dir(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_dir())
}

fn candidate_matches_revision(folder: &Path, expected_revision: &str) -> bool {
    let receipt_path = folder.join("receipt.json");
    if !real_dir(folder) || !regular_file(&receipt_path) {
        return false;
    }
    let Ok(file) = File::open(&receipt_path) else {
        return false;
    };
    let Ok(receipt) = serde_json::from_reader::<_, CandidateReceipt>(file.take(STATUS_LIMIT))
    else {
        return false;
    };
    receipt.target.revision == expected_revision
}

#[must_use]
pub(crate) fn read_observed(root: &Path, running_sha: Option<&str>) -> Observed {
    let path = root.join(STATUS_FILE);
    if !regular_file(&path) {
        return Observed::None;
    }
    let Ok(file) = File::open(&path) else {
        return Observed::None;
    };
    let Ok(status) = serde_json::from_reader::<_, StatusFile>(file.take(STATUS_LIMIT)) else {
        return Observed::None;
    };
    if status.version != 1 {
        return Observed::None;
    }
    match status.status.as_deref() {
        Some("ready") => {
            let (Some(candidate), Some(revision), Some(ready_since)) =
                (status.candidate, status.revision, status.ready_since)
            else {
                return Observed::None;
            };
            if !valid_candidate(&candidate) || !valid_sha(&revision) {
                return Observed::None;
            }
            if running_sha.is_some_and(|running| running == revision) {
                return Observed::None;
            }
            let folder = root.join(&candidate);
            if !candidate_matches_revision(&folder, &revision) {
                return Observed::None;
            }
            Observed::Ready {
                revision,
                ready_since,
            }
        }
        Some("retry") => Observed::Failed {
            stage: status.failure_stage,
        },
        _ => Observed::None,
    }
}

#[must_use]
pub(crate) fn age_days(ready_since: u64, now: u64) -> u64 {
    now.saturating_sub(ready_since)
        .checked_div(SECONDS_PER_DAY)
        .unwrap_or(0)
}

#[must_use]
pub(crate) fn ready_event(days: u64) -> Event {
    if days >= URGENT_DAYS {
        Event::ReadyUrgent
    } else if days >= AGED_DAYS {
        Event::ReadyAged
    } else {
        Event::ReadyFresh
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[derive(Debug)]
pub(crate) struct UpdatePill {
    pub(crate) state: State,
    pub(crate) observed: Observed,
    pub(crate) days: u64,
    pub(crate) failure_stage: Option<String>,
    pub(crate) root: Option<PathBuf>,
    pub(crate) focus: Option<gpui::FocusHandle>,
    pub(crate) snapshot: bool,
    pub(crate) now_override: Option<u64>,
    #[cfg(test)]
    pub(crate) saving_override: bool,
    #[cfg(test)]
    pub(crate) relaunch_calls: usize,
    #[cfg(test)]
    pub(crate) relaunch_result: Option<Result<(), String>>,
}

impl Default for UpdatePill {
    fn default() -> Self {
        Self {
            state: State::None,
            observed: Observed::None,
            days: 0,
            failure_stage: None,
            root: None,
            focus: None,
            snapshot: false,
            now_override: None,
            #[cfg(test)]
            saving_override: false,
            #[cfg(test)]
            relaunch_calls: 0,
            #[cfg(test)]
            relaunch_result: None,
        }
    }
}

impl UpdatePill {
    #[must_use]
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            state: self.state,
            observed: self.observed.clone(),
            days: self.days,
            failure_stage: self.failure_stage.clone(),
            root: self.root.clone(),
            focus: None,
            snapshot: true,
            now_override: self.now_override,
            #[cfg(test)]
            saving_override: self.saving_override,
            #[cfg(test)]
            relaunch_calls: self.relaunch_calls,
            #[cfg(test)]
            relaunch_result: self.relaunch_result.clone(),
        }
    }
    #[must_use]
    pub(crate) fn now(&self) -> u64 {
        self.now_override.unwrap_or_else(unix_now)
    }

    pub(crate) fn transition(&mut self, event: Event) -> &'static [Effect] {
        let Ok(outcome) = step(self.state, event) else {
            return &[];
        };
        self.state = outcome.to;
        if self.state == State::None {
            self.days = 0;
            self.failure_stage = None;
        }
        outcome.effects
    }

    pub(crate) fn apply(&mut self, observed: Observed, now: u64, write_in_flight: bool) -> bool {
        let before = (self.state, self.days, self.failure_stage.clone());
        self.observed = observed.clone();
        match observed {
            Observed::None => {
                self.transition(Event::Clear);
            }
            Observed::Failed { stage } => {
                self.failure_stage = stage;
                self.transition(Event::Fail);
            }
            Observed::Ready { ready_since, .. } => {
                let days = age_days(ready_since, now);
                self.days = days;
                if self.state == State::Saving && write_in_flight {
                    self.transition(Event::Busy);
                } else {
                    self.failure_stage = None;
                    self.transition(ready_event(days));
                }
            }
        }
        before != (self.state, self.days, self.failure_stage.clone())
    }

    pub(crate) fn sync_saving(&mut self, write_in_flight: bool) -> bool {
        if self.state != State::Saving || write_in_flight {
            return false;
        }
        let observed = self.observed.clone();
        let now = self.now();
        self.apply(observed, now, false)
    }

    #[must_use]
    pub(crate) fn clickable(&self) -> bool {
        matches!(self.state, State::Fresh | State::Aged | State::Urgent)
    }

    #[must_use]
    pub(crate) fn label(&self) -> Option<String> {
        match self.state {
            State::None => None,
            State::Fresh => Some("Relaunch to update".into()),
            State::Aged | State::Urgent => {
                Some(format!("Ready for {} days · Relaunch to update", self.days))
            }
            State::Saving => Some("Can’t relaunch · Saving draft…".into()),
            State::Relaunching => Some("Relaunching…".into()),
            State::Failed => Some(match self.failure_stage.as_deref() {
                None | Some("build") => "Update build failed · Retrying".into(),
                Some("activation" | "relaunch") => "Update relaunch failed · Retrying".into(),
                Some(_) => "Update check failed · Retrying".into(),
            }),
        }
    }
}

impl Shell {
    #[must_use]
    pub(crate) fn update_root(&self) -> Option<PathBuf> {
        if let Some(root) = &self.update.root {
            return Some(root.clone());
        }
        let Ok(root) = docket_platform::updater_dir() else {
            return None;
        };
        Some(root)
    }

    #[must_use]
    pub(crate) fn update_write_in_flight(&self) -> bool {
        #[cfg(test)]
        if self.update.saving_override {
            return true;
        }
        self.inbox.has_pending_write()
            || self.steps.has_pending_write()
            || self.machines.has_pending_write()
    }

    pub(crate) fn refresh_update_status(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.update_root() else {
            return;
        };
        let observed = read_observed(&root, docket_wire::SOURCE_SHA);
        let now = self.update.now();
        let busy = self.update_write_in_flight();
        let changed = self.update.apply(observed, now, busy);
        if self.refresh_revision() || changed {
            cx.notify();
        }
    }

    pub(crate) fn sync_update_saving(&mut self, cx: &mut Context<Self>) {
        self.update
            .focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        if self.update.snapshot {
            return;
        }
        let busy = self.update_write_in_flight();
        self.update.sync_saving(busy);
    }

    pub(crate) fn click_update_pill(&mut self, cx: &mut Context<Self>) {
        if !self.update.clickable() {
            return;
        }
        if self.update_write_in_flight() {
            self.update.transition(Event::Busy);
            cx.notify();
            return;
        }
        if self.save_relaunch_session(cx).is_err() {
            self.update.failure_stage = Some("relaunch".into());
            self.update.transition(Event::Fail);
            cx.notify();
            return;
        }
        let effects = self.update.transition(Event::Click);
        if !effects.contains(&Effect::SaveAndRelaunch) {
            return;
        }
        cx.notify();
        #[cfg(test)]
        if let Some(result) = self.update.relaunch_result.clone() {
            self.update.relaunch_calls = self.update.relaunch_calls.saturating_add(1);
            if result.is_err() {
                RelaunchSession::clear(self.journal.as_ref());
                self.update.failure_stage = Some("relaunch".into());
                self.update.transition(Event::Fail);
                cx.notify();
            }
            return;
        }
        let pid = std::process::id();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { docket_platform::run_updater_relaunch(pid) })
                .await;
            if result.is_err() {
                drop(this.update(cx, |shell, cx| {
                    RelaunchSession::clear(shell.journal.as_ref());
                    shell.update.failure_stage = Some("relaunch".into());
                    shell.update.transition(Event::Fail);
                    cx.notify();
                }));
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    #[test]
    fn table_covers_all_pairs_reaches_all_states_and_exports_mermaid() {
        let mut seen = 0usize;
        for row in TABLE {
            for &from in row.from {
                seen += 1;
                assert_eq!(step(from, row.event), row.result);
            }
        }
        assert_eq!(seen, 7 * 7);

        // Every state is reachable from State::None.
        let mut reached = vec![State::None];
        let mut changed = true;
        while changed {
            changed = false;
            for row in TABLE {
                if let Ok(outcome) = row.result {
                    for &from in row.from {
                        if reached.contains(&from) && !reached.contains(&outcome.to) {
                            reached.push(outcome.to);
                            changed = true;
                        }
                    }
                }
            }
        }
        assert_eq!(reached.len(), 7);
        assert!(mermaid().contains("stateDiagram-v2"));
    }

    #[test]
    fn table_never_relaunches_from_failed_or_saving_and_holds_relaunching() {
        for state in [
            State::None,
            State::Saving,
            State::Relaunching,
            State::Failed,
        ] {
            assert_eq!(step(state, Event::Click), Err(Refused::Ignored));
        }
        for state in [State::Fresh, State::Aged, State::Urgent] {
            let outcome = step(state, Event::Click).unwrap();
            assert_eq!(outcome.to, State::Relaunching);
            assert_eq!(outcome.effects, &[Effect::SaveAndRelaunch]);
        }
        // Stale ready polls cannot knock Relaunching back to Ready.
        for event in [Event::ReadyFresh, Event::ReadyAged, Event::ReadyUrgent] {
            assert_eq!(step(State::Relaunching, event), Err(Refused::Ignored));
        }
        // Saving returns to the exact Ready tier and waits for a new click.
        assert_eq!(
            step(State::Saving, Event::ReadyAged).unwrap().to,
            State::Aged
        );
        assert_eq!(
            step(State::Saving, Event::ReadyFresh).unwrap().to,
            State::Fresh
        );
        assert_eq!(
            step(State::Saving, Event::ReadyUrgent).unwrap().to,
            State::Urgent
        );
    }

    #[test]
    fn age_tiers_and_labels_match_design() {
        let mut pill = UpdatePill::default();
        let rev = "a".repeat(40);
        let ready = Observed::Ready {
            revision: rev,
            ready_since: 1_000_000,
        };
        pill.apply(ready.clone(), 1_000_000 + SECONDS_PER_DAY, false);
        assert_eq!(pill.state, State::Fresh);
        assert_eq!(pill.label().as_deref(), Some("Relaunch to update"));

        pill.apply(ready.clone(), 1_000_000 + 5 * SECONDS_PER_DAY, false);
        assert_eq!(pill.state, State::Aged);
        assert_eq!(
            pill.label().as_deref(),
            Some("Ready for 5 days · Relaunch to update")
        );

        pill.apply(ready, 1_000_000 + 8 * SECONDS_PER_DAY, false);
        assert_eq!(pill.state, State::Urgent);
        assert_eq!(
            pill.label().as_deref(),
            Some("Ready for 8 days · Relaunch to update")
        );
    }

    #[test]
    fn reader_validates_staged_candidate_receipt_and_ignores_matching_sha() {
        let dir = tempfile::tempdir().unwrap();
        let candidate = "build-0123456789abcdef0123456789abcdef";
        let rev = "1111111111111111111111111111111111111111";
        let folder = dir.path().join(candidate);
        fs::create_dir(&folder).unwrap();
        let receipt = format!(r#"{{"target":{{"generation":2,"revision":"{rev}"}},"files":{{}}}}"#);
        File::create(folder.join("receipt.json"))
            .unwrap()
            .write_all(receipt.as_bytes())
            .unwrap();
        let status = format!(
            r#"{{"version":1,"state":"Scheduled","status":"ready","candidate":"{candidate}","generation":2,"revision":"{rev}","ready_since":1700000000}}"#
        );
        File::create(dir.path().join(STATUS_FILE))
            .unwrap()
            .write_all(status.as_bytes())
            .unwrap();

        assert_eq!(
            read_observed(dir.path(), Some("2222222222222222222222222222222222222222")),
            Observed::Ready {
                revision: rev.into(),
                ready_since: 1_700_000_000,
            }
        );
        // Already running the staged revision -> hide the pill.
        assert_eq!(read_observed(dir.path(), Some(rev)), Observed::None);

        // Mismatched receipt revision -> refuse to show Ready.
        File::create(folder.join("receipt.json"))
            .unwrap()
            .write_all(
                br#"{"target":{"generation":2,"revision":"3333333333333333333333333333333333333333"},"files":{}}"#,
            )
            .unwrap();
        assert_eq!(read_observed(dir.path(), None), Observed::None);

        // Missing candidate directory -> refuse to show Ready.
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(read_observed(dir.path(), None), Observed::None);
    }
}
