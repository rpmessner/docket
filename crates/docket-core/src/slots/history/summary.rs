//! The replay read: the same lines in the same order as [`super::History::read`],
//! with the collision payloads a replay can never look at cut down, and a
//! derived checkpoint so a command line read parses only what was appended
//! since the last one.
//!
//! What a replay reads of a collision observation is, per ticket, the last one
//! in the file, the last one before each `startable` line, and on every line the
//! target and the handed-off head. Every other observation keeps those two
//! fields and drops its footprint, verdict and overlaps (most of the 3 KB a
//! collision line carries). Lines are never removed or reordered, because
//! replay identifies grants and attempts by line number.
//!
//! The checkpoint is a derived cache beside the history, never a source of slot
//! state. It is only used when the history's first and last 64 KiB before its
//! recorded length still hash the same; otherwise the read starts over.
use super::{Event, WaitLine};
use crate::slots::collision::{CollisionObservation, CollisionVerdict, Footprint};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::Path,
};

/// The checkpoint's name in the data folder.
pub const FILE: &str = "wait-history.summary.jsonl";
const VERSION: u32 = 1;
const ANCHOR: u64 = 64 * 1024;
/// A checkpoint is rewritten once this many history bytes follow it.
pub const REWRITE_AFTER: u64 = 4 * 1024 * 1024;

/// Lines in file order, thinned as they arrive.
#[derive(Debug, Default)]
pub struct Thinner {
    lines: Vec<WaitLine>,
    /// Per ticket, the index of its newest observation, which a replay may
    /// still read until a later one or a `startable` line settles it.
    open: BTreeMap<String, usize>,
}

impl Thinner {
    pub fn push(&mut self, line: WaitLine) {
        let index = self.lines.len();
        if line.event == Event::Startable {
            // The replay reads the newest observation as of this line.
            self.open.remove(&line.ticket);
        }
        if line.collision.is_some()
            && let Some(before) = self.open.insert(line.ticket.clone(), index)
            && let Some(superseded) = self.lines.get_mut(before)
        {
            thin(superseded);
        }
        self.lines.push(line);
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    #[must_use]
    pub fn lines(&self) -> &[WaitLine] {
        &self.lines
    }

    #[must_use]
    pub fn into_lines(self) -> Vec<WaitLine> {
        self.lines
    }
}

/// Keep what a replay reads of an observation that is not the newest one.
fn thin(line: &mut WaitLine) {
    let Some(observation) = line.collision.as_mut() else {
        return;
    };
    let heavy = observation.tip.is_some()
        || observation.roster_at.is_some()
        || observation.footprint != Footprint::default()
        || !observation.confirmed_overlaps.is_empty()
        || observation.verdict != CollisionVerdict::Clear;
    if heavy {
        **observation = CollisionObservation {
            target: observation.target.take(),
            tip: None,
            roster_at: None,
            footprint: Footprint::default(),
            handed_off_head: observation.handed_off_head.take(),
            confirmed_overlaps: BTreeMap::new(),
            verdict: CollisionVerdict::Clear,
        };
    }
}

#[derive(Serialize, Deserialize)]
struct Header {
    version: u32,
    /// History bytes the checkpoint covers, ending at a line boundary.
    bytes: u64,
    anchor: String,
}

/// Hash of the first and last 64 KiB of the first `bytes` of the history.
fn anchor(file: &mut fs::File, bytes: u64) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut window = |file: &mut fs::File, from: u64, to: u64| -> io::Result<()> {
        file.seek(SeekFrom::Start(from))?;
        let mut buf = Vec::new();
        file.take(to.saturating_sub(from)).read_to_end(&mut buf)?;
        hash.update(buf);
        Ok(())
    };
    window(file, 0, bytes.min(ANCHOR))?;
    window(file, bytes.saturating_sub(ANCHOR), bytes)?;
    Ok(hash
        .finalize()
        .iter()
        .fold(String::new(), |hex, byte| format!("{hex}{byte:02x}")))
}

/// The checkpoint's lines and the history bytes they cover, if it still
/// describes the start of `history`. A missing or unusable checkpoint is `None`.
fn load(dir: &Path, history: &mut fs::File, length: u64) -> io::Result<Option<(Thinner, u64)>> {
    let mut reader = BufReader::new(fs::File::open(dir.join(FILE))?);
    let mut head = String::new();
    reader.read_line(&mut head)?;
    let head: Header = serde_json::from_str(&head)?;
    if head.version != VERSION || head.bytes > length || head.bytes == 0 {
        return Ok(None);
    }
    if anchor(history, head.bytes)? != head.anchor {
        return Ok(None);
    }
    let mut thinner = Thinner::default();
    for line in reader.lines() {
        thinner.push(serde_json::from_str(&line?)?);
    }
    Ok(Some((thinner, head.bytes)))
}

fn save(dir: &Path, history: &mut fs::File, thinner: &Thinner, bytes: u64) -> io::Result<()> {
    let head = Header {
        version: VERSION,
        bytes,
        anchor: anchor(history, bytes)?,
    };
    let mut out = tempfile::NamedTempFile::new_in(dir)?;
    {
        let mut write = io::BufWriter::new(out.as_file_mut());
        serde_json::to_writer(&mut write, &head).map_err(io::Error::other)?;
        write.write_all(b"\n")?;
        for line in thinner.lines() {
            serde_json::to_writer(&mut write, line).map_err(io::Error::other)?;
            write.write_all(b"\n")?;
        }
        write.flush()?;
    }
    out.persist(dir.join(FILE)).map_err(|error| error.error)?;
    Ok(())
}

/// Every line of the history that parses, in file order, thinned. A missing
/// file is an empty history. The checkpoint is a best-effort cache: a failure
/// to read or write it falls back to the history alone.
/// # Errors
/// Fails when the history exists but cannot be read.
pub fn read(dir: &Path, path: &Path, rewrite_after: u64) -> io::Result<Vec<WaitLine>> {
    read_inner(dir, path, Some(rewrite_after))
}

/// Read as for replay, using a valid checkpoint if present but never writing one.
/// # Errors
/// Fails on the same reads as [`read`].
pub(super) fn read_only(dir: &Path, path: &Path) -> io::Result<Vec<WaitLine>> {
    read_inner(dir, path, None)
}

fn read_inner(dir: &Path, path: &Path, rewrite_after: Option<u64>) -> io::Result<Vec<WaitLine>> {
    let mut file = match fs::File::open(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        result => result?,
    };
    let length = file.metadata()?.len();
    let (mut thinner, start) = match load(dir, &mut file, length) {
        Ok(Some(checkpoint)) => checkpoint,
        Ok(None) | Err(_) => (Thinner::default(), 0),
    };
    file.seek(SeekFrom::Start(start))?;
    let mut reader = BufReader::with_capacity(
        1 << 20,
        file.try_clone()?.take(length.saturating_sub(start)),
    );
    let mut complete = start;
    let mut raw = Vec::new();
    let mut tail = None;
    loop {
        raw.clear();
        if reader.read_until(b'\n', &mut raw)? == 0 {
            break;
        }
        let terminated = raw.last() == Some(&b'\n');
        // A line that does not parse is skipped, as in the full read.
        let parsed = serde_json::from_slice::<WaitLine>(&raw).into_iter().next();
        if terminated {
            complete = complete.saturating_add(u64::try_from(raw.len()).unwrap_or(0));
            thinner.extend_one(parsed);
        } else {
            tail = parsed;
        }
    }
    if rewrite_after.is_some_and(|threshold| complete.saturating_sub(start) >= threshold) {
        drop(save(dir, &mut file, &thinner, complete));
    }
    if let Some(line) = tail {
        thinner.push(line);
    }
    Ok(thinner.into_lines())
}

impl Thinner {
    fn extend_one(&mut self, line: Option<WaitLine>) {
        if let Some(line) = line {
            self.push(line);
        }
    }
}
