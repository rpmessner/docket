//! One request per Unix connection. A JSON line in each direction, followed
//! by a binary payload (PNG or JSONL) to EOF for shot and events only.
use serde::{Deserialize, Serialize};
use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Board,
    Graph(Option<String>),
    Questions,
    Timeline,
    Pulls,
    Question(String),
    Evidence(String, usize),
    ViewerNext,
    ViewerPrevious,
    ViewerClose,
    Answer(String, Response),
    Repo(String),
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
pub struct WindowState {
    pub pid: u32,
    pub screen: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_open: Option<String>,
    pub repo: Option<String>,
    pub selection: Option<String>,
    #[serde(default)]
    pub question_exits: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub waiting_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub pulls_by_repo: std::collections::BTreeMap<PathBuf, usize>,
    #[serde(default)]
    pub pulls: std::collections::BTreeMap<PathBuf, Vec<u64>>,
    pub epic: Option<String>,
    pub zoom: Option<i64>,
    pub pan: Option<[i64; 2]>,
    pub scroll: Scroll,
    pub size: [f32; 2],
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Scroll {
    pub board: [f32; 2],
    pub drawer: [f32; 2],
    pub repos: [f32; 2],
    pub notices: [f32; 2],
    pub finished: [f32; 2],
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Record {
    pub time: u64,
    pub pid: u32,
    pub source: String,
    pub repo: Option<String>,
    pub epic: Option<String>,
    #[serde(flatten)]
    pub detail: Detail,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Detail {
    Navigation(Transition),
    Approved {
        number: u64,
    },
    NoticeFailed {
        question: String,
        reason: String,
    },
    Gesture(Transition),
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
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Transition {
    pub state: String,
    pub event: String,
    pub next: String,
    pub refused: Option<String>,
    pub target: Option<String>,
}

/// # Errors
/// Requires an absolute runtime directory.
pub fn runtime() -> io::Result<PathBuf> {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("docket"))
        .ok_or_else(|| io::Error::other("no running docket window: set XDG_RUNTIME_DIR"))
}

/// # Errors
/// Fails on timeout, invalid JSON, truncation or oversized headers.
pub fn read<T: serde::de::DeserializeOwned>(
    stream: &UnixStream,
) -> io::Result<(T, BufReader<&UnixStream>)> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(stream);
    let mut bytes = Vec::new();
    reader.by_ref().take(16384).read_until(b'\n', &mut bytes)?;
    if bytes.last() != Some(&b'\n') {
        return Err(io::Error::other("missing or too long window message"));
    }
    Ok((serde_json::from_slice(&bytes)?, reader))
}

/// # Errors
/// Fails on serialization, timeout or disconnect.
pub fn write(mut stream: &UnixStream, header: &impl Serialize, body: &[u8]) -> io::Result<()> {
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut bytes = serde_json::to_vec(header)?;
    bytes.push(b'\n');
    stream.write_all(&bytes)?;
    stream.write_all(body)
}
