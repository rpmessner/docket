//! Private, per-window-process diagnostic snapshot. No window, event or repo identifiers on disk.
use super::{journal_dir, journal_options};
use std::io::{self, Read};

const FILE: &str = "swipes.log";

/// # Errors
/// Returns a state directory or read error. No recorded gestures gives an empty log.
pub fn swipe_log() -> io::Result<String> {
    let mut text = String::new();
    match journal_options().read(true).open(journal_dir()?.join(FILE)) {
        Ok(file) => {
            file.take(16384).read_to_string(&mut text)?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    Ok(text)
}

#[cfg(any(test, target_os = "macos"))]
pub(super) mod record {
    use std::{
        collections::VecDeque,
        io::{self, Write},
        path::Path,
    };

    #[derive(Default)]
    struct Ring(VecDeque<(usize, String, String)>);

    pub(crate) enum Entry {
        Start(usize, String),
        Outcome(usize, String),
    }

    impl Ring {
        fn apply(&mut self, entry: Entry) {
            match entry {
                Entry::Start(id, line) => {
                    if self.0.len() == 32 {
                        self.0.pop_front();
                    }
                    self.0.push_back((id, line, String::new()));
                }
                Entry::Outcome(id, result) => {
                    if let Some(row) = self.0.iter_mut().find(|row| row.0 == id) {
                        row.2 = result;
                    }
                }
            }
        }

        fn save(&self, dir: &Path) -> io::Result<()> {
            std::fs::create_dir_all(dir)?;
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            for (_, start, outcome) in &self.0 {
                writeln!(file, "{start}{outcome}")?;
            }
            file.persist(dir.join(super::FILE))?;
            Ok(())
        }
    }

    // Never do filesystem work or wait for a writer inside scrollWheel:.
    #[cfg(target_os = "macos")]
    pub(crate) fn send(entry: Entry) {
        use std::sync::{
            OnceLock,
            mpsc::{SyncSender, sync_channel},
        };
        static QUEUE: OnceLock<SyncSender<Entry>> = OnceLock::new();
        let queue = QUEUE.get_or_init(|| {
            let (tx, rx) = sync_channel(128);
            drop(std::thread::Builder::new().spawn(move || {
                let Ok(dir) = super::journal_dir() else {
                    return;
                };
                let mut ring = Ring::default();
                for item in &rx {
                    ring.apply(item);
                    for next in rx.try_iter() {
                        ring.apply(next);
                    }
                    drop(ring.save(&dir));
                }
            }));
            tx
        });
        drop(queue.try_send(entry));
    }

    #[cfg(test)]
    mod tests {
        use super::{Entry, Ring};
        use std::os::unix::fs::PermissionsExt;

        #[test]
        fn late_completion_updates_only_its_own_retained_start() {
            let mut ring = Ring::default();
            for id in 0..33 {
                ring.apply(Entry::Start(id, format!("sample {id}")));
            }
            ring.apply(Entry::Outcome(0, " evicted".into()));
            ring.apply(Entry::Outcome(1, " pending".into()));
            ring.apply(Entry::Outcome(1, " Back".into()));
            let dir = tempfile::tempdir().expect("scratch");
            ring.save(dir.path()).expect("snapshot");
            let path = dir.path().join(super::super::FILE);
            let text = std::fs::read_to_string(&path).expect("snapshot");
            assert_eq!(text.lines().count(), 32);
            assert_eq!(text.lines().next(), Some("sample 1 Back"));
            assert_eq!(text.lines().last(), Some("sample 32"));
            assert!(!text.contains("evicted"));
            assert_eq!(
                path.metadata().expect("mode").permissions().mode() & 0o777,
                0o600
            );
        }
    }
}
