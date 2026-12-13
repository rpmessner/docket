//! Each snapshot arms its watches before reading. A change during that read
//! stays queued; the next snapshot replaces the whole watch set.
use async_io::Async;
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use std::{io, os::fd::OwnedFd, path::Path};

#[derive(Debug)]
pub struct Watch(Async<OwnedFd>);
impl Watch {
    /// # Errors
    /// Fails if the host cannot create a watch set.
    pub fn new() -> io::Result<Self> {
        Ok(Self(Async::new(inotify::init(
            CreateFlags::NONBLOCK | CreateFlags::CLOEXEC,
        )?)?))
    }
    /// # Errors
    /// Fails if neither the directory nor an existing ancestor can be watched.
    pub fn directory(&self, path: &Path) -> io::Result<()> {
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
                Ok(_) => return Ok(()),
                Err(rustix::io::Errno::NOENT) => (),
                Err(e) => return Err(e.into()),
            }
        }
        Err(io::ErrorKind::NotFound.into())
    }
    fn read(fd: &OwnedFd) -> io::Result<()> {
        rustix::io::read(fd, &mut [0u8; 4096])
            .map(|_| ())
            .map_err(Into::into)
    }
    /// # Errors
    /// Fails when the watch cannot be read.
    pub async fn changed(&self) -> io::Result<()> {
        self.0.read_with(Self::read).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};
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
            Watch::read(watch.0.get_ref()).expect_err("idle").kind(),
            io::ErrorKind::WouldBlock
        );
        writeln!(fs::File::create(&file).expect("open"), "changed").expect("edit");
        Watch::read(watch.0.get_ref()).expect("edit notification");
        fs::rename(stage, file).expect("replace");
        Watch::read(watch.0.get_ref()).expect("rename notification");
    }
}
