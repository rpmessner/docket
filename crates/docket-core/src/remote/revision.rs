//! Far machine running revisions for the far tab: what the peer reports, and when a mismatch clears.
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

const STATUS_FILE: &str = "schedule-status.json";
const STATUS_LIMIT: u64 = 64 * 1024;

/// What the far machine's updater reports, reduced to the far tab's vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Updater {
    /// Installed and nothing pending.
    Current,
    /// Checking, building or activating a newer revision.
    Updating,
    /// Staged and verified; waiting for a click on the peer.
    Ready,
    /// The last attempt failed; the updater retries on its own.
    Retrying,
    /// Blocked on an owner-reviewed fork port.
    WaitingFork,
    /// Blocked on a live guard update.
    WaitingHook,
    /// The peer's updater cannot reach the desktop.
    Offline,
    /// Automatic updates were never enabled, or the status file is absent.
    NotEnabled,
    /// Rejected, replayed, incompatible, or an unreadable status.
    Unverified,
}

/// The peer's revisions as the far snapshot reports them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PeerRevision {
    /// Full SHA of the running window; only set while `window_open`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_sha: Option<String>,
    pub window_open: bool,
    /// Full SHA of the installed docket CLI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_sha: Option<String>,
    pub updater: Updater,
    /// Bounded stage name for `Retrying`: build, check, activation or relaunch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_stage: Option<String>,
}

impl PeerRevision {
    /// The revision the peer is actually running: the window's when open, else the installed CLI.
    #[must_use]
    pub fn shown(&self) -> Option<&str> {
        if self.window_open {
            self.running_sha.as_deref()
        } else {
            self.installed_sha.as_deref()
        }
    }

    /// An open window runs an older revision than the installed CLI, so a relaunch would switch it.
    #[must_use]
    pub fn relaunch_pending(&self) -> bool {
        match (&self.running_sha, &self.installed_sha) {
            (Some(running), Some(installed)) => self.window_open && running != installed,
            _ => false,
        }
    }
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha != "0000000000000000000000000000000000000000"
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

#[derive(serde::Deserialize)]
struct Status {
    version: u8,
    #[serde(default, rename = "status")]
    state: Option<String>,
    #[serde(default)]
    blocker: Option<String>,
    #[serde(default)]
    failure_stage: Option<String>,
}

/// Read the updater's `schedule-status.json`. A missing file means automatic updates were
/// never enabled; an unreadable or unknown one is reported as unverified.
#[must_use]
pub fn read_updater(root: &Path) -> (Updater, Option<String>) {
    let path = root.join(STATUS_FILE);
    match path.symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (Updater::NotEnabled, None);
        }
        Ok(meta) if meta.is_file() => {}
        _ => return (Updater::Unverified, None),
    }
    let Ok(file) = fs::File::open(&path) else {
        return (Updater::Unverified, None);
    };
    let Ok(status) = serde_json::from_reader::<_, Status>(io::Read::take(file, STATUS_LIMIT))
    else {
        return (Updater::Unverified, None);
    };
    if status.version != 1 {
        return (Updater::Unverified, None);
    }
    let stage = status
        .failure_stage
        .filter(|s| !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_lowercase()));
    let updater = match status.state.as_deref() {
        Some("current") => Updater::Current,
        Some("checking" | "building" | "activating") => Updater::Updating,
        Some("ready") => Updater::Ready,
        Some("retry") => Updater::Retrying,
        Some("waiting") => match status.blocker.as_deref() {
            Some("fork") => Updater::WaitingFork,
            Some("hook") => Updater::WaitingHook,
            _ => Updater::Unverified,
        },
        Some("offline") => Updater::Offline,
        Some("not enrolled") => Updater::NotEnabled,
        _ => Updater::Unverified,
    };
    (updater, stage)
}

/// Build the peer's view from what the far machine can see locally.
#[must_use]
pub fn observe(
    window_open: bool,
    running: Option<String>,
    installed: Option<&str>,
    updater: (Updater, Option<String>),
) -> PeerRevision {
    let valid = |sha: String| valid_sha(&sha).then_some(sha);
    PeerRevision {
        running_sha: running.and_then(valid),
        window_open,
        installed_sha: installed.map(str::to_owned).and_then(valid),
        updater: updater.0,
        failure_stage: updater.1,
    }
}

docket_fsm::machine! {
    states { Unchecked, Agreed, Different, LastKnownDifferent, Unknown }
    events { FreshMatch, FreshDiff, FreshNoRevision, Lost }
    effects { Remember, Retain, Forget, Clear }
    refusals {}
    transitions {
        Unchecked + FreshMatch => Agreed / [Clear];
        Unchecked + FreshDiff => Different / [Remember];
        Unchecked + FreshNoRevision => Unknown / [Forget];
        Unchecked + Lost => Unknown / [Retain];

        Agreed + FreshMatch => Agreed / [Clear];
        Agreed + FreshDiff => Different / [Remember];
        Agreed + FreshNoRevision => Unknown / [Forget];
        Agreed + Lost => Agreed / [Retain];

        Different + FreshMatch => Agreed / [Clear];
        Different + FreshDiff => Different / [Remember];
        Different + FreshNoRevision => Unknown / [Forget];
        Different + Lost => LastKnownDifferent / [Retain];

        LastKnownDifferent + FreshMatch => Agreed / [Clear];
        LastKnownDifferent + FreshDiff => Different / [Remember];
        LastKnownDifferent + FreshNoRevision => Unknown / [Forget];
        LastKnownDifferent + Lost => LastKnownDifferent / [Retain];

        Unknown + FreshMatch => Agreed / [Clear];
        Unknown + FreshDiff => Different / [Remember];
        Unknown + FreshNoRevision => Unknown / [Forget];
        Unknown + Lost => Unknown / [Retain];
    }
    refuse {}
}

/// The fresh event for a connected snapshot. Agreement needs equal full SHAs and no pending relaunch.
#[must_use]
pub fn fresh_event(here: Option<&str>, peer: Option<&PeerRevision>) -> Event {
    match (here, peer.and_then(PeerRevision::shown)) {
        (Some(here), Some(shown)) => {
            if here == shown && peer.is_some_and(|p| !p.relaunch_pending()) {
                Event::FreshMatch
            } else {
                Event::FreshDiff
            }
        }
        _ => Event::FreshNoRevision,
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, PeerRevision, State, TABLE, Updater, fresh_event, step};

    const HERE: &str = "c7e4a920b14d9f6e208a31c74e55f0921a8b0002";
    const OLD: &str = "8f3c2a109e4b7c12d83f6a0512c9e74a3b9c0001";

    fn peer(running: Option<&str>, installed: Option<&str>) -> PeerRevision {
        PeerRevision {
            running_sha: running.map(str::to_owned),
            window_open: running.is_some(),
            installed_sha: installed.map(str::to_owned),
            updater: Updater::Current,
            failure_stage: None,
        }
    }

    #[test]
    fn every_pair_has_one_rule() {
        for state in [
            State::Unchecked,
            State::Agreed,
            State::Different,
            State::LastKnownDifferent,
            State::Unknown,
        ] {
            for event in [
                Event::FreshMatch,
                Event::FreshDiff,
                Event::FreshNoRevision,
                Event::Lost,
            ] {
                let rows: Vec<_> = TABLE
                    .iter()
                    .filter(|r| r.from.contains(&state) && r.event == event)
                    .collect();
                assert_eq!(rows.len(), 1, "{state:?} {event:?}");
                assert!(step(state, event).is_ok());
            }
        }
    }

    #[test]
    fn only_fresh_agreement_clears_a_mismatch() {
        for state in [State::Different, State::LastKnownDifferent, State::Unknown] {
            let clears = step(state, Event::FreshMatch).unwrap();
            assert_eq!(clears.to, State::Agreed);
            assert!(clears.effects.contains(&Effect::Clear));
            assert_ne!(step(state, Event::Lost).unwrap().to, State::Agreed);
        }
        let lost = step(State::Different, Event::Lost).unwrap();
        assert_eq!(lost.to, State::LastKnownDifferent);
        assert!(lost.effects.contains(&Effect::Retain));
    }

    fn status(json: &str) -> (Updater, Option<String>) {
        let dir = tempfile::tempdir().unwrap();
        std::io::Write::write_all(
            &mut std::fs::File::create(dir.path().join("schedule-status.json")).unwrap(),
            json.as_bytes(),
        )
        .unwrap();
        super::read_updater(dir.path())
    }

    #[test]
    fn updater_status_maps_to_the_far_vocabulary() {
        let read = |state: &str| status(&format!(r#"{{"version":1,"status":"{state}"}}"#)).0;
        assert_eq!(read("current"), Updater::Current);
        assert_eq!(read("building"), Updater::Updating);
        assert_eq!(read("ready"), Updater::Ready);
        assert_eq!(read("not enrolled"), Updater::NotEnabled);
        assert_eq!(read("offline"), Updater::Offline);
        assert_eq!(read("rejected"), Updater::Unverified);
        assert_eq!(read("incompatible updater"), Updater::Unverified);
        assert_eq!(
            status(r#"{"version":1,"status":"waiting","blocker":"fork"}"#).0,
            Updater::WaitingFork
        );
        assert_eq!(
            status(r#"{"version":1,"status":"waiting","blocker":"hook"}"#).0,
            Updater::WaitingHook
        );
        assert_eq!(
            status(r#"{"version":1,"status":"waiting"}"#).0,
            Updater::Unverified
        );
        assert_eq!(
            status(r#"{"version":1,"status":"retry","failure_stage":"build"}"#),
            (Updater::Retrying, Some("build".into()))
        );
        assert_eq!(
            status(r#"{"version":2,"status":"current"}"#).0,
            Updater::Unverified
        );
    }

    #[test]
    fn missing_status_file_means_updates_were_never_enabled() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(super::read_updater(dir.path()).0, Updater::NotEnabled);
    }

    #[test]
    fn fresh_event_compares_full_shas_and_pending_relaunch() {
        assert_eq!(
            fresh_event(Some(HERE), Some(&peer(Some(HERE), Some(HERE)))),
            Event::FreshMatch
        );
        assert_eq!(
            fresh_event(Some(HERE), Some(&peer(Some(OLD), Some(OLD)))),
            Event::FreshDiff
        );
        assert_eq!(
            fresh_event(Some(HERE), Some(&peer(Some(HERE), Some(OLD)))),
            Event::FreshDiff
        );
        assert_eq!(
            fresh_event(Some(HERE), Some(&peer(None, Some(OLD)))),
            Event::FreshDiff
        );
        assert_eq!(
            fresh_event(Some(HERE), Some(&peer(None, None))),
            Event::FreshNoRevision
        );
        assert_eq!(
            fresh_event(None, Some(&peer(Some(OLD), None))),
            Event::FreshNoRevision
        );
        assert_eq!(fresh_event(Some(HERE), None), Event::FreshNoRevision);
    }
}
