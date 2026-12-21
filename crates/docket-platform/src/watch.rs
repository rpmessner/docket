//! Each snapshot arms its watches before reading. A change during that read
//! stays queued; the next snapshot replaces the whole watch set.
use async_io::Async;
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    ffi::{OsStr, OsString},
    io,
    mem::MaybeUninit,
    os::{fd::OwnedFd, unix::ffi::OsStrExt},
    path::Path,
    sync::Mutex,
};

// None means every child; Some is the union of explicitly watched names.
type Interests = BTreeMap<i32, Option<BTreeSet<OsString>>>;

#[derive(Debug)]
pub struct Watch(Async<OwnedFd>, Mutex<Interests>);
impl Watch {
    /// # Errors
    /// Fails if the host cannot create a watch set.
    pub fn new() -> io::Result<Self> {
        Ok(Self(
            Async::new(inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?)?,
            Mutex::default(),
        ))
    }
    /// # Errors
    /// Fails if neither the directory nor an existing ancestor can be watched.
    pub fn directory(&self, path: &Path) -> io::Result<()> {
        self.register(path, None)
    }
    /// Watch a particular file, including creation and atomic replacement.
    /// # Errors
    /// Fails when no existing ancestor can be watched.
    pub fn file(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
        self.register(parent, Some(name))
    }
    fn register<'a>(&self, path: &'a Path, mut name: Option<&'a OsStr>) -> io::Result<()> {
        let mut interests = self
            .1
            .lock()
            .map_err(|_poison| io::Error::other("watch poisoned"))?;
        let mask = WatchFlags::ONLYDIR
            | WatchFlags::CLOSE_WRITE
            | WatchFlags::MODIFY
            | WatchFlags::CREATE
            | WatchFlags::MOVED_TO
            | WatchFlags::MOVED_FROM
            | WatchFlags::DELETE
            | WatchFlags::DELETE_SELF
            | WatchFlags::MOVE_SELF
            | WatchFlags::ATTRIB;
        for parent in path.ancestors() {
            match inotify::add_watch(self.0.get_ref(), parent, mask) {
                Ok(wd) => {
                    match (interests.entry(wd), name) {
                        (Entry::Occupied(mut entry), None) => {
                            entry.insert(None);
                        }
                        (Entry::Vacant(entry), name) => {
                            entry.insert(name.map(|name| BTreeSet::from([name.to_owned()])));
                        }
                        (Entry::Occupied(mut entry), Some(name)) => {
                            if let Some(names) = entry.get_mut() {
                                names.insert(name.to_owned());
                            }
                        }
                    }
                    return Ok(());
                }
                Err(rustix::io::Errno::NOENT) => {
                    if name.is_some() {
                        name = parent.file_name();
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(io::ErrorKind::NotFound.into())
    }
    fn read(&self, fd: &OwnedFd) -> io::Result<()> {
        let interests = self
            .1
            .lock()
            .map_err(|_poison| io::Error::other("watch poisoned"))?;
        let mut buf = [MaybeUninit::uninit(); 4096];
        let mut reader = inotify::Reader::new(fd, &mut buf);
        loop {
            let event = reader.next()?;
            if event.events().contains(ReadFlags::QUEUE_OVERFLOW)
                || interests.get(&event.wd()).is_none_or(|names| {
                    names.as_ref().is_none_or(|names| {
                        event
                            .file_name()
                            .is_none_or(|name| names.contains(OsStr::from_bytes(name.to_bytes())))
                    })
                })
            {
                return Ok(());
            }
        }
    }
    /// # Errors
    /// Fails when the watch cannot be read.
    pub async fn changed(&self) -> io::Result<()> {
        self.0.read_with(|fd| self.read(fd)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};
    #[test]
    fn file_watch_ignores_a_sibling_lock_but_not_atomic_replacement() {
        let dir = tempfile::tempdir().expect("fixture");
        let record = dir.path().join("record.json");
        let stage = dir.path().join("new");
        fs::File::create(&stage).expect("staged");
        let watch = Watch::new().expect("inotify");
        watch.file(&record).expect("watch");
        fs::File::create(dir.path().join("history.lock")).expect("lock");
        assert_eq!(
            watch
                .read(watch.0.get_ref())
                .expect_err("unrelated lock")
                .kind(),
            io::ErrorKind::WouldBlock
        );
        fs::rename(stage, record).expect("replace");
        watch.read(watch.0.get_ref()).expect("rename notification");
    }

    #[test]
    fn edits_and_atomic_replacement_wake_an_idle_reader() {
        let dir = tempfile::tempdir().expect("fixture");
        let tickets = dir.path().join("tickets");
        fs::create_dir(&tickets).expect("tickets");
        let file = tickets.join("test-1.md");
        let stage = dir.path().join("new");
        fs::File::create(&file).expect("initial");
        fs::File::create(&stage).expect("staged");
        let watch = Watch::new().expect("inotify");
        watch.directory(&tickets).expect("watch");
        assert_eq!(
            watch.read(watch.0.get_ref()).expect_err("idle").kind(),
            io::ErrorKind::WouldBlock
        );
        writeln!(fs::File::create(&file).expect("open"), "changed").expect("edit");
        watch.read(watch.0.get_ref()).expect("edit notification");
        fs::rename(stage, file).expect("replace");
        watch.read(watch.0.get_ref()).expect("rename notification");
    }
}
