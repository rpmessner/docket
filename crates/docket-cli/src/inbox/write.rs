//! Owner writes from the inbox: what a key means for an item, and the one call that saves it.
//! The call goes through the shared owner operations at the exact record the owner saw.
use super::{
    approve,
    data::{Details, Item, Record},
};
use docket_core::{
    Repository,
    coordinator::Config,
    owner_ops::{self, QuestionRepeat, StepNoticeAttempt, StepOutcome},
    question::{Action, Kind, Question},
    steps::OwnerStep,
};
use docket_platform::owner_boundary::{self, Verdict};
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// What a write would record, shown on the review screen before it is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Intent {
    Accept,
    Pick(Vec<String>),
    Write(String),
    Done(Option<String>),
    CannotDo(String),
    /// Approve the pull request at the head shown on its review screen.
    Approve,
}
impl Intent {
    pub(super) const fn send_label(&self) -> &'static str {
        match self {
            Self::Accept | Self::Pick(_) | Self::Write(_) => "Send answer",
            Self::Done(_) => "Mark done",
            Self::CannotDo(_) => "Cannot do",
            Self::Approve => "Approve this head",
        }
    }

    /// The key that sends from the review screen. Approve needs a capital, which no
    /// other review accepts and which a compose submission never produces.
    pub(super) const fn confirm_key(&self) -> char {
        match self {
            Self::Approve => 'A',
            Self::Accept | Self::Pick(_) | Self::Write(_) | Self::Done(_) | Self::CannotDo(_) => {
                's'
            }
        }
    }

    pub(super) const fn saved_label(&self) -> &'static str {
        match self {
            Self::Accept | Self::Pick(_) | Self::Write(_) => "Answer saved",
            Self::Done(_) => "Step marked done",
            Self::CannotDo(_) => "Cannot do saved",
            Self::Approve => "Approved for this head",
        }
    }

    /// Lines of the review screen: the exact text that will be recorded.
    pub(super) fn lines(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Accept => vec![("Answer", "Accept".into())],
            Self::Pick(items) => items.iter().map(|i| ("Answer", i.clone())).collect(),
            Self::Write(text) => vec![("Answer", text.clone())],
            Self::Done(Some(text)) => vec![("Result", text.clone())],
            Self::Done(None) => vec![("Result", "No result".into())],
            Self::CannotDo(text) => vec![("Reason", text.clone())],
            Self::Approve => Vec::new(),
        }
    }
}

/// Text the owner composes before reviewing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Draft {
    Answer,
    Result,
    Reason,
}
impl Draft {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Answer => "Answer",
            Self::Result => "Result (optional)",
            Self::Reason => "Reason (required)",
        }
    }

    /// # Errors
    /// The owner operation's own refusal of a blank required text.
    pub(super) fn intent(self, text: &str) -> Result<Intent, &'static str> {
        match self {
            Self::Answer if text.trim().is_empty() => Err("Write an answer first."),
            Self::Answer => Ok(Intent::Write(text.to_owned())),
            Self::Result if text.trim().is_empty() => Ok(Intent::Done(None)),
            Self::Result => Ok(Intent::Done(Some(text.to_owned()))),
            Self::Reason if text.trim().is_empty() => Err("A reason is required."),
            Self::Reason => Ok(Intent::CannotDo(text.to_owned())),
        }
    }
}

/// What one key does while an item is open.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Plan {
    Send(Intent),
    Compose(Draft),
    Mark(usize),
}

/// Keys offered for an item: a, 1-9, p and t for questions; d and c for steps.
/// Design questions and research reviews offer none. A pull request offers `a`, which only
/// opens its review; the capital `A` there is what sends.
pub(super) fn plan(item: &Item, key: char) -> Option<Plan> {
    match &item.record {
        Record::Question(q) => question_plan(q, key),
        Record::Step(_) => match key {
            'd' => Some(Plan::Compose(Draft::Result)),
            'c' => Some(Plan::Compose(Draft::Reason)),
            _ => None,
        },
        Record::Pull(_) => (key == 'a').then_some(Plan::Send(Intent::Approve)),
    }
}

fn question_plan(q: &Question, key: char) -> Option<Plan> {
    // Digit keys 1-9 number the options in the order the question lists them.
    let index = "123456789".find(key);
    let option = index.and_then(|i| q.header.options.get(i));
    match (q.header.kind, key) {
        (Kind::Confirm, 'a') => Some(Plan::Send(Intent::Accept)),
        (Kind::Text | Kind::Choice | Kind::Multi, 't') => Some(Plan::Compose(Draft::Answer)),
        (Kind::Choice, _) => option.map(|o| Plan::Send(Intent::Pick(vec![o.clone()]))),
        (Kind::Multi, _) => index.filter(|_| option.is_some()).map(Plan::Mark),
        _ => None,
    }
}

/// The marked options in the order the question lists them.
pub(super) fn marked(q: &Question, marks: &BTreeSet<usize>) -> Vec<String> {
    marks
        .iter()
        .filter_map(|i| q.header.options.get(*i).cloned())
        .collect()
}

/// Keys shown on a writable item's detail screen.
pub(super) fn hints(item: &Item, marks: &BTreeSet<usize>) -> Vec<String> {
    match &item.record {
        Record::Question(q) => match q.header.kind {
            Kind::Confirm => vec!["a Accept".into()],
            Kind::Text => vec!["t Write answer".into()],
            Kind::Choice | Kind::Multi => {
                let multi = q.header.kind == Kind::Multi;
                let mut rows: Vec<String> = q
                    .header
                    .options
                    .iter()
                    .enumerate()
                    .map(|(i, option)| {
                        let mark = match (multi, marks.contains(&i)) {
                            (false, _) => "",
                            (true, true) => "[x] ",
                            (true, false) => "[ ] ",
                        };
                        format!("{} {mark}{option}", i.saturating_add(1))
                    })
                    .collect();
                if multi {
                    rows.push("p Review marked options".into());
                }
                rows.push("t Write an answer instead".into());
                rows
            }
            Kind::Design | Kind::Review => Vec::new(),
        },
        Record::Step(_) => vec![
            "d Done (with an optional result)".into(),
            "c Cannot do (with a reason)".into(),
        ],
        Record::Pull(_) => vec!["a Review approval".into()],
    }
}

/// Whether the current process and this checkout are the proved owner-only setup.
pub(super) trait Boundary {
    fn proved(&self, root: &Path) -> bool;
}

#[derive(Debug, Default)]
pub(super) struct Host;
impl Boundary for Host {
    fn proved(&self, root: &Path) -> bool {
        #[cfg(feature = "scratch-owner")]
        if std::env::var_os("DOCKET_INBOX_SCRATCH_OWNER")
            .is_some_and(|dir| !dir.is_empty() && root.starts_with(dir))
        {
            return true;
        }
        Repository::common_dir(root)
            .is_ok_and(|common| owner_boundary::check(root, &common) == Verdict::Proved)
    }
}

#[derive(Debug)]
pub(super) enum Target {
    Question(Box<Question>),
    Step(Box<OwnerStep>),
    Pull(Box<Details>),
}

/// One write, ready to send: the record exactly as it was shown.
#[derive(Debug)]
pub(super) struct Job {
    root: PathBuf,
    target: Target,
    intent: Intent,
}
impl Job {
    pub(super) fn new(item: &Item, intent: Intent) -> Option<Self> {
        let target = match &item.record {
            Record::Question(q) => Target::Question(q.clone()),
            Record::Step(s) => Target::Step(s.clone()),
            Record::Pull(p) => Target::Pull(p.clone()),
        };
        // A pull request is only ever approved, and nothing else is.
        if (intent == Intent::Approve) != matches!(target, Target::Pull(_)) {
            return None;
        }
        Some(Self {
            root: item.root().to_owned(),
            target,
            intent,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Delivered,
    NotDelivered,
    Nobody,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Done {
    Saved(Notice),
    Refused(String),
    /// Approve found the live pull request no longer at the head shown.
    Moved,
    /// The save thread ended without an answer; the record may or may not have changed.
    Unknown,
}

/// Save once. Delivery follows publication and never changes the saved record.
pub(super) fn execute(job: &Job) -> Done {
    execute_with(job, &Host, None)
}

/// `execute` with the boundary and the forge search path chosen, for tests.
pub(super) fn execute_with(job: &Job, boundary: &dyn Boundary, path: Option<&OsStr>) -> Done {
    match (&job.target, &job.intent) {
        (Target::Pull(seen), Intent::Approve) => {
            match approve::save(&job.root, seen, boundary, path) {
                approve::Outcome::Saved { notice_failure } => {
                    Done::Saved(if notice_failure.is_some() {
                        Notice::NotDelivered
                    } else {
                        Notice::Delivered
                    })
                }
                approve::Outcome::Moved => Done::Moved,
                approve::Outcome::Refused(reason) => Done::Refused(reason),
            }
        }
        (Target::Pull(_), _) => Done::Refused("Not an approval.".into()),
        (_, Intent::Approve) => Done::Refused("Only a pull request is approved.".into()),
        (Target::Question(seen), intent) => {
            let action = match intent {
                Intent::Accept => Action::Accept,
                Intent::Pick(items) => Action::Pick(items.clone()),
                Intent::Write(text) => Action::Write(text.clone()),
                Intent::Done(_) | Intent::CannotDo(_) | Intent::Approve => {
                    return Done::Refused("Not an answer.".into());
                }
            };
            match owner_ops::respond_question(&job.root, seen, action, QuestionRepeat::Once, false)
            {
                Ok(saved) => Done::Saved(saved.notice.map_or(Notice::Nobody, |notice| {
                    let config = Config::read();
                    let (_, sent) = match &config {
                        Ok(config) => notice.deliver(Some(config)),
                        Err(_) => notice.deliver(None),
                    };
                    if sent.is_ok() {
                        Notice::Delivered
                    } else {
                        Notice::NotDelivered
                    }
                })),
                Err(owner_ops::QuestionError::EmptyAnswer) => {
                    Done::Refused("Write an answer first.".into())
                }
                Err(owner_ops::QuestionError::Save(e)) => Done::Refused(e.to_string()),
            }
        }
        (Target::Step(seen), intent) => {
            let outcome = match intent {
                Intent::Done(result) => StepOutcome::Done(result.as_deref()),
                Intent::CannotDo(reason) => StepOutcome::CannotDo(reason),
                Intent::Accept | Intent::Pick(_) | Intent::Write(_) | Intent::Approve => {
                    return Done::Refused("Not a step outcome.".into());
                }
            };
            match owner_ops::respond_step(&job.root, seen, outcome) {
                Ok((_, notice)) => Done::Saved(notice.map_or(Notice::Nobody, |notice| {
                    if StepNoticeAttempt::First(notice).run(&job.root).1.is_ok() {
                        Notice::Delivered
                    } else {
                        Notice::NotDelivered
                    }
                })),
                Err(owner_ops::StepError::EmptyReason) => {
                    Done::Refused("A reason is required.".into())
                }
                Err(owner_ops::StepError::EmptyResult) => {
                    Done::Refused("The result is blank.".into())
                }
                Err(owner_ops::StepError::Save(e)) => Done::Refused(e.to_string()),
            }
        }
    }
}
