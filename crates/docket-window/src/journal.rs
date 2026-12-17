use docket_platform::{journal_id, journal_options as options};
use docket_wire::Cursor;
use docket_wire::{Detail, Record};
#[derive(serde::Deserialize)]
struct Stamp {
    time: u64,
}
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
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
impl Journal {
    pub(super) fn open() -> io::Result<Self> {
        let root = docket_platform::journal_dir()?;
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
        self.record_on("Local", source, repo, epic, detail);
    }
    pub(super) fn record_on(
        &self,
        machine: &str,
        source: &str,
        repo: Option<String>,
        epic: Option<String>,
        detail: Detail,
    ) {
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let record = Record {
            machine: machine.into(),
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
        #[cfg(test)]
        if self.0.join("simulate-full-disk").exists() {
            return Err(io::ErrorKind::StorageFull.into());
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
                let inode = journal_id(&file.metadata()?);
                if let Some(c) = cursor.filter(|c| c.inode == inode) {
                    bytes.clear();
                    file.seek(SeekFrom::Start(c.offset))?;
                } else if name == OLD
                    && cursor.is_some()
                    && self
                        .0
                        .join(CURRENT)
                        .metadata()
                        .is_ok_and(|m| Some(journal_id(&m)) == cursor.map(|c| c.inode))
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
mod tests;

#[cfg(test)]
mod record_tests {
    use super::*;
    #[test]
    fn empty_click_is_timestamped_and_escaped() {
        let record = line(&Record {
            machine: "Local".into(),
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
