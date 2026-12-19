//! Grant notices (docs/specs/build-slots.md, decision 22): the text and timing
//! of "Slot granted: docket-abc, fix round. Start it by 14:32.", sent to the
//! project's coordinator on the existing notice route.
//!
//! What a read owes is its own new grant lines. A grant is written once, under
//! the machine lock, so a window read and a CLI read of the same grant see it
//! once: the second reader finds it in the history and writes nothing new. A
//! re-grant after a lapse is a new line with a new time, so it is owed again.
use super::{
    JobKind,
    history::{Event, WaitLine},
    reading::GRANT_FOR,
};
use jiff::tz::TimeZone;

/// The grant lines a read appended, in order: one notice each.
#[must_use]
pub fn owed(lines: &[WaitLine]) -> Vec<&WaitLine> {
    lines
        .iter()
        .filter(|line| line.event == Event::Granted)
        .collect()
}

/// The grant's expiry in local time, `HH:MM`.
#[must_use]
pub fn start_by(line: &WaitLine, zone: &TimeZone) -> Option<String> {
    let Ok(expires) = line.at.checked_add(GRANT_FOR) else {
        return None;
    };
    Some(expires.to_zoned(zone.clone()).strftime("%H:%M").to_string())
}

/// The job's name in the notice.
#[must_use]
pub const fn job_name(job: JobKind) -> &'static str {
    match job {
        JobKind::New => "build",
        JobKind::DesignRound => "design round",
        JobKind::FixRound => "fix round",
        JobKind::Resume => "resume",
        JobKind::StepUp => "step-up",
        JobKind::AfterPick => "build after pick",
        JobKind::SelfBuild => "self build",
    }
}

/// A start time is `HH:MM` and nothing else, so it cannot carry a line break or a second command.
#[must_use]
pub fn valid_start_by(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 5
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            2 => *byte == b':',
            _ => byte.is_ascii_digit(),
        })
}

/// The notice's body, without the route's `[docket]` prefix.
#[must_use]
pub fn text(ticket: &str, job: JobKind, start_by: &str) -> String {
    format!(
        "Slot granted: {ticket}, {}. Start it by {start_by}.",
        job_name(job)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;

    fn grant(at: &str) -> WaitLine {
        WaitLine::new(
            at.parse::<Timestamp>().unwrap(),
            Event::Granted,
            "docket",
            "docket-abc",
            JobKind::FixRound,
        )
    }

    #[test]
    fn only_granted_lines_are_owed_a_notice() {
        let started = WaitLine::new(
            "2026-12-19T10:00:00Z".parse().unwrap(),
            Event::Started,
            "docket",
            "docket-abc",
            JobKind::New,
        );
        let lines = [started, grant("2026-12-19T10:00:00Z")];
        assert_eq!(owed(&lines), [&lines[1]]);
    }

    #[test]
    fn start_by_is_the_expiry_in_local_time() {
        let line = grant("2026-12-19T14:22:05Z");
        assert_eq!(
            start_by(&line, &TimeZone::UTC).as_deref(),
            Some("14:32"),
            "grant plus ten minutes, whole minutes"
        );
        let zone = TimeZone::get("America/New_York").unwrap();
        assert_eq!(start_by(&line, &zone).as_deref(), Some("09:32"));
    }

    #[test]
    fn notice_text_names_the_ticket_job_and_time() {
        assert_eq!(
            text("docket-abc", JobKind::FixRound, "14:32"),
            "Slot granted: docket-abc, fix round. Start it by 14:32."
        );
        assert_eq!(job_name(JobKind::New), "build");
        assert_eq!(job_name(JobKind::SelfBuild), "self build");
    }

    #[test]
    fn start_by_must_be_a_plain_clock_time() {
        for good in ["00:00", "14:32", "23:59"] {
            assert!(valid_start_by(good), "{good}");
        }
        for bad in ["", "14:3", "14:320", "14-32", "1 :32", "14:32\n", "14:3x"] {
            assert!(!valid_start_by(bad), "{bad:?}");
        }
    }
}
