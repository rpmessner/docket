//! One request per Unix connection. A bounded JSON header in each direction,
//! followed by length-prefixed state JSON or the existing PNG/JSONL payload.
//!
//! `State` and `Send` requests opt into v2 with a `{"v2": request}` header.
//! Their state replies use `{"state_body": byte_length}` and that many JSON
//! bytes. A v1 window rejects the request before dispatch. A v1 client can
//! still receive inline state if it fits, or an upgrade error otherwise.
pub mod connect;
mod frame;
pub mod journal;

pub use docket_platform::control::runtime;
pub use frame::{INVALID_REQUEST, ReplyFormat, exchange, read, read_request, write, write_reply};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Board,
    Home,
    List,
    Focus,
    Split(Option<u8>),
    Tickets,
    Decisions,
    Graph(Option<String>),
    EpicMap(Option<String>),
    FocusEpic(String),
    FollowBlocker { epic: String, ticket: String },
    GraphBack,
    Questions,
    Timeline,
    Triage,
    Backlog,
    Pulls,
    Question(String),
    Evidence(String, usize),
    ViewerNext,
    ViewerPrevious,
    ViewerClose,
    Answer(String, Response),
    Repo(String),
    AllProjects,
    Select(String),
    Go(String),
    Ungo(String),
    Document(String),
    Back,
    Close,
    Next,
    Previous,
    ZoomIn,
    ZoomOut,
    Reset,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Response {
    Accept,
    Pick(Vec<String>),
    Write(String),
    RequestEvidence,
    SetAside,
    Reopen,
    Resend,
    Mark(usize),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Cursor {
    pub inode: u64,
    pub offset: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    State,
    PullFinished(String),
    Send(Action),
    Shot,
    Events { since: u64, cursor: Option<Cursor> },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    State(Box<WindowState>),
    Shot(u64),
    Events(Cursor),
    Error(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PendingRequest {
    pub path: PathBuf,
    pub prefix: String,
    pub tickets: usize,
    pub requester: String,
    pub state: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StalledTicket {
    pub id: String,
    pub title: String,
    pub why: String,
    pub root: String,
}

/// Pinned by the installer at compile time, never read from the running environment.
pub const SOURCE_SHA: Option<&str> = option_env!("DOCKET_SOURCE_SHA");

/// The desktop install receipt: the revision the installer verified and its
/// monotonic generation (a rollback is a newer generation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledRevision {
    pub generation: u64,
    pub source_sha: String,
}

/// Reads the install receipt leniently: anything unreadable or invalid is `None`.
#[must_use]
pub fn read_install_receipt(path: &std::path::Path) -> Option<InstalledRevision> {
    use std::io::Read as _;
    #[derive(Deserialize)]
    struct Receipt {
        version: u8,
        generation: u64,
        source_sha: String,
    }
    if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
        return None;
    }
    let Ok(file) = std::fs::File::open(path) else {
        return None;
    };
    let Ok(receipt) = serde_json::from_reader::<_, Receipt>(file.take(4096)) else {
        return None;
    };
    let sha = receipt.source_sha;
    let full = sha.len() == 40
        && sha != "0".repeat(40)
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
    (receipt.version == 1 && receipt.generation > 0 && full).then_some(InstalledRevision {
        generation: receipt.generation,
        source_sha: sha,
    })
}

/// The first seven characters of a SHA, for people.
#[must_use]
pub fn short_sha(sha: &str) -> &str {
    sha.get(..7).unwrap_or(sha)
}

/// How a running window's revision compares with the installed revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    /// Same revision: nothing to say.
    Same,
    /// The installed revision is newer than the running window.
    CliNewer,
    /// The running window is newer than the installed revision.
    WindowNewer,
    /// Different revisions, and the generations cannot order them.
    Different,
    /// The running window does not report its revision.
    Unknown,
}

/// `window` and `installed` are (source SHA, install generation). A generation
/// is known only when it came from an install receipt for that same SHA.
#[must_use]
pub fn relation(window: (Option<&str>, Option<u64>), installed: (&str, Option<u64>)) -> Relation {
    let (Some(window_sha), window_gen) = window else {
        return Relation::Unknown;
    };
    if window_sha == installed.0 {
        return Relation::Same;
    }
    match (window_gen, installed.1) {
        (Some(w), Some(i)) if i > w => Relation::CliNewer,
        (Some(w), Some(i)) if w > i => Relation::WindowNewer,
        _ => Relation::Different,
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct WindowState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha: Option<String>,
    /// The install generation the window started from, when its receipt matched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation: Option<u64>,
    #[serde(default = "local")]
    pub machine: String,
    #[serde(default)]
    pub stalled: std::collections::BTreeMap<PathBuf, Vec<StalledTicket>>,
    #[serde(default)]
    pub stalled_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    pub pid: u32,
    #[serde(default)]
    pub requests: Vec<PendingRequest>,
    #[serde(default)]
    pub history_length: usize,
    /// Zero-based index in this window's history.
    #[serde(default)]
    pub history_position: usize,
    pub screen: String,
    #[serde(default)]
    pub layout: String,
    #[serde(default)]
    pub split_basis_points: u32,
    #[serde(default)]
    pub tickets: String,
    #[serde(default)]
    pub ticket_selection: Option<String>,
    #[serde(default)]
    pub decisions: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_to: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_open: Option<String>,
    #[serde(default)]
    pub all_projects: bool,
    pub repo: Option<String>,
    pub selection: Option<String>,
    #[serde(default)]
    pub question_exits: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub waiting_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub coordinators: std::collections::BTreeMap<PathBuf, String>,
    #[serde(default)]
    pub coordinator_warnings: std::collections::BTreeMap<PathBuf, String>,
    #[serde(default)]
    pub undelivered_answers: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub pulls_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub go_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub pickup_by_repo:
        std::collections::BTreeMap<PathBuf, std::collections::BTreeMap<String, Pickup>>,
    #[serde(default)]
    pub backlog_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub backlog: std::collections::BTreeMap<PathBuf, Vec<String>>,
    #[serde(default)]
    pub pulls: std::collections::BTreeMap<PathBuf, Vec<u64>>,
    pub epic: Option<String>,
    pub graph_mode: Option<String>,
    pub graph_filter: Option<String>,
    pub map_scroll: Option<f32>,
    #[serde(default)]
    pub graph_blockers: std::collections::BTreeMap<String, Vec<GraphBlocker>>,
    #[serde(default)]
    pub graph_highlight: Option<String>,
    pub zoom: Option<i64>,
    pub pan: Option<[i64; 2]>,
    pub scroll: Scroll,
    pub size: [f32; 2],
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GraphBlocker {
    pub ticket: String,
    pub title: Option<String>,
    pub epic: Option<String>,
    pub epic_title: Option<String>,
    pub repo: Option<String>,
    pub resolved: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Pickup {
    pub pickup: String,
    pub reason: Option<String>,
    pub warning: Option<String>,
    pub pulls_checked: bool,
}

fn local() -> String {
    "Local".into()
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Scroll {
    pub board: [f32; 2],
    #[serde(default)]
    pub questions: [f32; 2],
    #[serde(default)]
    pub list: [f32; 2],
    #[serde(default)]
    pub timeline: [f32; 2],
    pub drawer: [f32; 2],
    pub repos: [f32; 2],
    pub notices: [f32; 2],
    pub finished: [f32; 2],
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    #[serde(default = "local")]
    pub machine: String,
    pub time: u64,
    pub pid: u32,
    pub source: String,
    pub repo: Option<String>,
    pub epic: Option<String>,
    #[serde(flatten)]
    pub detail: Detail,
}
/// For Epic, Record.epic identifies the target; for All it is just the visible graph.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchScope {
    Epic,
    All,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Detail {
    Navigation(Transition),
    BatchGo {
        scope: BatchScope,
        count: usize,
        ids: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    BatchUndo {
        count: usize,
        ids: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    SentBack {
        number: u64,
    },
    Approved {
        number: u64,
    },
    WakeFailed {
        ids: String,
        reason: String,
    },
    NoticeFailed {
        question: String,
        reason: String,
    },
    /// Relaunch to update could not start the installed docket. The reason
    /// (with its path) stays in this log; the window shows plain copy.
    RelaunchFailed {
        reason: String,
    },
    /// GitHub refused a read for rate limiting. `message` is its own line;
    /// `rate_limit` is the quota read once right after. No token is ever here.
    GithubRefused {
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_after: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        rate_limit: Option<String>,
        /// The refused response's own `X-Ratelimit-*` headers and error type/code.
        #[serde(skip_serializing_if = "Option::is_none", default)]
        refused: Option<String>,
    },
    /// A coordinator notice (approval or question answer) was delivered.
    /// `subject` names the question id or pull URL; never the notice text.
    NoticeSent {
        subject: String,
    },
    Gesture(Transition),
    Search {
        results: usize,
    },
    Click {
        hit: Option<String>,
    },
    Scroll {
        delta: [f32; 2],
        position: [f32; 2],
    },
    Zoom {
        percent: i64,
        pan: [i64; 2],
        #[serde(skip_serializing_if = "Option::is_none")]
        delta: Option<[f32; 2]>,
        #[serde(skip_serializing_if = "Option::is_none")]
        position: Option<[f32; 2]>,
    },
    DragEnd {
        pan: [i64; 2],
        #[serde(skip_serializing_if = "Option::is_none")]
        delta: Option<[i64; 2]>,
    },
    Resize {
        size: [f32; 2],
    },
    Frame {
        ms: u64,
    },
    Reload {
        ms: u64,
    },
    /// A kind written by a newer docket. Readers skip it; it is never written.
    #[serde(other)]
    Unknown,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Transition {
    pub state: String,
    pub event: String,
    pub next: String,
    pub refused: Option<String>,
    pub target: Option<String>,
}

#[cfg(test)]
mod revision_tests {
    use super::*;
    use std::io::Write;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    #[test]
    fn relation_orders_only_by_generation() {
        assert_eq!(relation((Some(A), None), (A, None)), Relation::Same);
        assert_eq!(relation((Some(A), Some(2)), (A, Some(5))), Relation::Same);
        assert_eq!(relation((None, Some(1)), (A, Some(2))), Relation::Unknown);
        assert_eq!(
            relation((Some(A), Some(1)), (B, Some(2))),
            Relation::CliNewer
        );
        assert_eq!(
            relation((Some(A), Some(3)), (B, Some(2))),
            Relation::WindowNewer
        );
        assert_eq!(relation((Some(A), None), (B, Some(2))), Relation::Different);
        assert_eq!(relation((Some(A), Some(2)), (B, None)), Relation::Different);
        assert_eq!(
            relation((Some(A), Some(2)), (B, Some(2))),
            Relation::Different
        );
    }

    #[test]
    fn receipt_reader_accepts_only_valid_receipts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("install-receipt.json");
        let read = |body: &str| {
            Write::write_all(&mut std::fs::File::create(&path).unwrap(), body.as_bytes()).unwrap();
            read_install_receipt(&path)
        };
        assert_eq!(
            read(&format!(
                r#"{{"version":1,"generation":4,"source_sha":"{A}"}}"#
            )),
            Some(InstalledRevision {
                generation: 4,
                source_sha: A.into()
            })
        );
        assert_eq!(
            read(&format!(
                r#"{{"version":2,"generation":4,"source_sha":"{A}"}}"#
            )),
            None
        );
        assert_eq!(
            read(&format!(
                r#"{{"version":1,"generation":0,"source_sha":"{A}"}}"#
            )),
            None
        );
        assert_eq!(
            read(r#"{"version":1,"generation":4,"source_sha":"ABC"}"#),
            None
        );
        assert_eq!(read("not json"), None);
        assert_eq!(read_install_receipt(&dir.path().join("missing")), None);
    }
}
