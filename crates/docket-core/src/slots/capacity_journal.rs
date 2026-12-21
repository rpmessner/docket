//! Capacity run format v2: `UTC timestamp<TAB>snapshot JSON<TAB>deltas`.
//! Each delta is one ASCII digit, the seconds since the preceding read. The
//! final run needs no newline, so extending it never rewrites an earlier byte.
use super::snapshot::Snapshot;
use jiff::{Span, Timestamp, civil::Date, tz::TimeZone};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

const DAY_BYTES: u64 = 128 * 1024 * 1024;
const SNAPSHOT_BYTES: usize = 32 * 1024;
const RUN_BYTES: usize = 64 * 1024;
const PREVIOUS_DAYS: i64 = 13;
const MAX_GAP: u8 = 6;

pub(super) fn append(journal: &Path, snapshot: &Snapshot) -> io::Result<()> {
    let body = serde_json::to_vec(snapshot).map_err(io::Error::other)?;
    if body.len() > SNAPSHOT_BYTES {
        return Ok(());
    }
    let dir = journal.join("wait-capacity");
    fs::create_dir_all(&dir)?;
    let day = snapshot.at.to_zoned(TimeZone::UTC).date();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(dir.join(format!("{day}.runs")))?;
    let len = file.metadata()?.len();
    let room = DAY_BYTES.saturating_sub(len);
    if room == 0 {
        return Ok(());
    }
    if len == 0 {
        prune(&dir, day);
    }
    let tail = read_tail(&mut file, len)?;
    if let Some(delta) = extension(&tail, &body, snapshot.at) {
        return file.write_all(&[delta]);
    }
    let separator = if len == 0 || tail.ends_with(b"\n") {
        ""
    } else {
        "\n"
    };
    let mut row = format!("{separator}{}\t", snapshot.at).into_bytes();
    row.extend_from_slice(&body);
    row.push(b'\t');
    if u64::try_from(row.len()).map_err(io::Error::other)? <= room {
        file.write_all(&row)?;
    }
    Ok(())
}

fn read_tail(file: &mut File, len: u64) -> io::Result<Vec<u8>> {
    let count = len.min(u64::try_from(RUN_BYTES).map_err(io::Error::other)?);
    let offset = i64::try_from(count)
        .map_err(io::Error::other)?
        .saturating_neg();
    let mut tail = vec![0; usize::try_from(count).map_err(io::Error::other)?];
    file.seek(SeekFrom::End(offset))?;
    file.read_exact(&mut tail)?;
    Ok(tail)
}

fn extension(tail: &[u8], body: &[u8], at: Timestamp) -> Option<u8> {
    let last = tail.rsplit(|b| *b == b'\n').next()?;
    if last.len() >= RUN_BYTES {
        return None;
    }
    let mut fields = last.splitn(3, |b| *b == b'\t');
    let Ok(start) = std::str::from_utf8(fields.next()?) else {
        return None;
    };
    let Ok(start) = start.parse::<Timestamp>() else {
        return None;
    };
    if fields.next()? != body {
        return None;
    }
    let elapsed = fields.next()?.iter().try_fold(0_i64, |total, code| {
        let seconds = code.checked_sub(b'0').filter(|n| *n <= MAX_GAP)?;
        total.checked_add(i64::from(seconds))
    })?;
    let duration = at.duration_since(start);
    if duration.subsec_nanos() != 0 {
        return None;
    }
    let Ok(delta) = u8::try_from(duration.as_secs().checked_sub(elapsed)?) else {
        return None;
    };
    (delta <= MAX_GAP).then(|| b'0'.saturating_add(delta))
}

fn prune(dir: &Path, today: Date) {
    let Ok(keep_from) = today.checked_sub(Span::new().days(PREVIOUS_DAYS)) else {
        return;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        let name = entry.file_name();
        let Some(stem) = name
            .to_str()
            .and_then(|s| s.strip_suffix(".runs").or_else(|| s.strip_suffix(".jsonl")))
        else {
            continue;
        };
        if let Ok(day) = stem.parse::<Date>()
            && day < keep_from
            && day.to_string() == stem
        {
            drop(fs::remove_file(entry.path()));
        }
    }
}
