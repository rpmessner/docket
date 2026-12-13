use docket_wire::Cursor;
use docket_wire::{Detail, Record};
#[derive(serde::Deserialize)]
struct Stamp {
    time: u64,
}
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
    time::SystemTime,
};

const LIMIT: u64 = 4 * 1024 * 1024;
const CURRENT: &str = "events.jsonl";
const OLD: &str = "events.jsonl.1";

pub(super) struct Journal(pub PathBuf);
fn line(record: &Record) -> io::Result<String> {
    let mut text = serde_json::to_string(record)?;
    text.push('\n');
    Ok(text)
}
fn options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
    options
}
impl Journal {
    pub(super) fn open() -> io::Result<Self> {
        let root = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::home_dir().map(|p| p.join(".local/state")))
            .ok_or_else(|| io::Error::other("no state directory"))?
            .join("docket");
        fs::create_dir_all(&root)?;
        Ok(Self(root))
    }
    // A separate lock survives renames and coordinates independent windows.
    fn lock(&self) -> io::Result<File> {
        let lock = options()
            .append(true)
            .create(true)
            .open(self.0.join("events.lock"))?;
        lock.lock()?;
        Ok(lock)
    }
    pub(super) fn record(
        &self,
        source: &str,
        repo: Option<String>,
        epic: Option<String>,
        detail: Detail,
    ) {
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let record = Record {
            time: u64::try_from(time).unwrap_or(u64::MAX),
            pid: std::process::id(),
            source: source.to_owned(),
            repo,
            epic,
            detail,
        };
        if let Err(e) = line(&record).and_then(|s| self.append(&s, LIMIT)) {
            drop(writeln!(io::stderr(), "docket interaction log: {e}"));
        }
    }
    fn append(&self, record: &str, limit: u64) -> io::Result<()> {
        let _guard = self.lock()?;
        let path = self.0.join(CURRENT);
        let mut file = options().create(true).append(true).open(&path)?;
        if file
            .metadata()?
            .len()
            .saturating_add(record.len().try_into().unwrap_or(u64::MAX))
            > limit
        {
            fs::rename(&path, self.0.join(OLD))?;
            file = options().create_new(true).append(true).open(path)?;
        }
        file.write_all(record.as_bytes())
    }
    pub(super) fn events(
        &self,
        since: u64,
        cursor: Option<Cursor>,
    ) -> io::Result<(Cursor, Vec<u8>)> {
        let mut bytes = Vec::new();
        let mut next = Cursor {
            inode: 0,
            offset: 0,
        };
        {
            let _guard = self.lock()?;
            for name in [OLD, CURRENT] {
                let mut file = match options().read(true).open(self.0.join(name)) {
                    Ok(file) => file,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(e),
                };
                let inode = file.metadata()?.ino();
                if let Some(c) = cursor.filter(|c| c.inode == inode) {
                    bytes.clear();
                    file.seek(SeekFrom::Start(c.offset))?;
                } else if name == OLD
                    && cursor.is_some()
                    && self
                        .0
                        .join(CURRENT)
                        .metadata()
                        .is_ok_and(|m| Some(m.ino()) == cursor.map(|c| c.inode))
                {
                    continue;
                }
                Read::by_ref(&mut file)
                    .take(LIMIT)
                    .read_to_end(&mut bytes)?;
                next = Cursor {
                    inode,
                    offset: file.stream_position()?,
                };
            }
        }
        if since > 0 {
            bytes = bytes
                .split_inclusive(|b| *b == b'\n')
                .filter(|line| serde_json::from_slice::<Stamp>(line).is_ok_and(|v| v.time >= since))
                .flatten()
                .copied()
                .collect();
        }
        Ok((next, bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_click_is_timestamped_and_escaped() {
        let record = line(&Record {
            time: 123,
            pid: 77,
            source: "window".into(),
            repo: Some("example\nrepo".into()),
            epic: None,
            detail: Detail::Click { hit: None },
        })
        .expect("line");
        assert_eq!(record.lines().count(), 1);
        let value: Record = serde_json::from_str(&record).expect("json");
        assert_eq!((value.time, value.pid), (123, 77));
        assert!(matches!(value.detail, Detail::Click { hit: None }));
    }
    #[test]
    fn rotation_and_follow_do_not_repeat_a_line() {
        let tmp = tempfile::tempdir().expect("state");
        let journal = Journal(tmp.path().to_owned());
        journal.append("{\"time\":1}\n", 20).expect("first");
        let (cursor, _) = journal.events(0, None).expect("cursor");
        journal.append("{\"time\":2}\n", 20).expect("rotate");
        assert_eq!(
            journal.events(0, Some(cursor)).expect("follow").1,
            b"{\"time\":2}\n"
        );
        assert_eq!(journal.events(2, None).expect("since").1, b"{\"time\":2}\n");
    }
}
