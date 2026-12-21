//! One snapshot, one waiter. Any edit, root change or overflow asks the caller
//! to replace the entire snapshot. Dropping it stops the native streams.
use std::{
    collections::BTreeSet,
    fs,
    future::poll_fn,
    io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

docket_fsm::machine! {
    states { Watching, Dirty, Failed }
    events { Change, Fail, Check }
    effects { Wake, Rescan, Report }
    refusals {}
    transitions {
        Watching + Change => Dirty / [Wake];
        Dirty + Change => Dirty;
        Failed + Change => Failed;
        Watching | Dirty + Fail => Failed / [Wake];
        Failed + Fail => Failed;
        Watching + Check => Watching;
        Dirty + Check => Watching / [Rescan];
        Failed + Check => Failed / [Report];
    }
    refuse {}
}

#[derive(Debug)]
struct Pending {
    directories: BTreeSet<PathBuf>,
    files: BTreeSet<PathBuf>,
    file_parents: BTreeSet<PathBuf>,
    state: State,
    waiter: Option<Waker>,
    failure: Option<io::Error>,
}

impl Pending {
    fn apply(&mut self, event: Event) -> &'static [Effect] {
        let Ok(next) = step(self.state, event);
        self.state = next.to;
        next.effects
    }
}

#[derive(Debug)]
struct Signal(Mutex<Pending>);

impl Signal {
    fn paths(&self, paths: &[PathBuf]) {
        let pending = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Native streams are recursive. Match inotify's directory and immediate
        // children only, not every build output or git object in a checkout.
        if paths.iter().any(|path| {
            pending.directories.contains(path)
                || pending.files.contains(path)
                || pending.file_parents.contains(path)
                || path
                    .parent()
                    .is_some_and(|parent| pending.directories.contains(parent))
        }) {
            drop(pending);
            self.receive(Ok(()));
        }
    }

    fn receive(&self, result: io::Result<()>) {
        let mut pending = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let event = match result {
            Ok(()) => Event::Change,
            Err(error) => {
                pending.failure.get_or_insert(error);
                Event::Fail
            }
        };
        if pending.apply(event).contains(&Effect::Wake)
            && let Some(waiter) = pending.waiter.take()
        {
            drop(pending);
            waiter.wake();
        }
    }
}

#[derive(Debug)]
pub struct Watch {
    signal: Arc<Signal>,
    #[cfg(target_os = "macos")]
    streams: Mutex<std::collections::BTreeMap<PathBuf, notify::FsEventWatcher>>,
}

impl Watch {
    /// # Errors
    /// Directory registration reports native stream errors.
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            #[cfg(target_os = "macos")]
            streams: Mutex::default(),
            signal: Arc::new(Signal(Mutex::new(Pending {
                directories: BTreeSet::new(),
                files: BTreeSet::new(),
                file_parents: BTreeSet::new(),
                state: State::Watching,
                waiter: None,
                failure: None,
            }))),
        })
    }

    fn register(&self, root: &Path, child: Option<&Path>) -> io::Result<()> {
        {
            let mut pending = self
                .signal
                .0
                .lock()
                .map_err(|_poison| io::Error::other("watch poisoned"))?;
            if let Some(child) = child {
                pending.files.insert(root.join(child));
                pending.file_parents.insert(root.to_owned());
            } else {
                pending.directories.insert(root.to_owned());
            }
        }
        #[cfg(target_os = "macos")]
        self.arm(root)?;
        Ok(())
    }

    /// # Errors
    /// Fails when the nearest existing directory cannot be watched.
    pub fn directory(&self, path: &Path) -> io::Result<()> {
        self.register_ancestor(path, None)
    }

    /// Watch a particular file, including creation and atomic replacement.
    /// # Errors
    /// Fails when no existing ancestor can be watched.
    pub fn file(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
        self.register_ancestor(parent, Some(Path::new(name)))
    }

    fn register_ancestor(&self, path: &Path, file: Option<&Path>) -> io::Result<()> {
        let requested = std::path::absolute(path)?;
        for ancestor in requested.ancestors() {
            let before = match fs::metadata(ancestor) {
                Ok(meta) if meta.is_dir() => meta,
                Ok(_) => return Err(io::ErrorKind::NotADirectory.into()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            let missing = requested
                .strip_prefix(ancestor)
                .map_err(io::Error::other)?
                .components()
                .next();
            self.register(
                &ancestor.canonicalize()?,
                file.map(|name| {
                    missing
                        .as_ref()
                        .map_or(name, |child| Path::new(child.as_os_str()))
                }),
            )?;
            // Close the discovery-to-arm race: a new intermediate component
            // or replacement means this snapshot needs a fresh watch set.
            let replaced = !fs::metadata(ancestor)
                .is_ok_and(|now| (before.dev(), before.ino()) == (now.dev(), now.ino()));
            let appeared = missing.is_some_and(|child| ancestor.join(child).exists());
            if replaced || appeared {
                self.signal.receive(Ok(()));
            }
            return Ok(());
        }
        Err(io::ErrorKind::NotFound.into())
    }

    /// # Errors
    /// Returns a stream failure instead of silently waiting forever.
    pub async fn changed(&self) -> io::Result<()> {
        poll_fn(|cx| {
            let mut pending = self
                .signal
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let effects = pending.apply(Event::Check);
            if effects.contains(&Effect::Report) {
                Poll::Ready(Err(pending
                    .failure
                    .take()
                    .unwrap_or_else(|| io::Error::other("watch stopped"))))
            } else if effects.contains(&Effect::Rescan) {
                Poll::Ready(Ok(()))
            } else {
                pending.waiter = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}

#[cfg(target_os = "macos")]
impl Signal {
    fn native(&self, result: notify::Result<notify::Event>) {
        match result {
            // Dropped batches need not identify a registered child.
            Ok(event) if event.need_rescan() || event.paths.is_empty() => self.receive(Ok(())),
            Ok(event) => self.paths(&event.paths),
            Err(error) => self.receive(Err(io::Error::other(error))),
        }
    }
}

#[cfg(target_os = "macos")]
impl Watch {
    fn arm(&self, root: &Path) -> io::Result<()> {
        use notify::{Config, FsEventWatcher, RecursiveMode, Watcher};
        // notify restarts its entire FSEvents stream on each watch() call.
        // Never interrupt an armed stream while later directories are read.
        // Include the parent to see the root itself moved or replaced.
        let tree = root.parent().unwrap_or(root);
        let mut streams = self
            .streams
            .lock()
            .map_err(|_poison| io::Error::other("watch poisoned"))?;
        if tree.ancestors().any(|path| streams.contains_key(path)) {
            return Ok(());
        }
        let signal = Arc::clone(&self.signal);
        let mut stream = FsEventWatcher::new(move |event| signal.native(event), Config::default())
            .map_err(io::Error::other)?;
        stream
            .watch(tree, RecursiveMode::Recursive)
            .map_err(io::Error::other)?;
        streams.insert(tree.to_owned(), stream);
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod signal_tests {
    use super::*;
    use std::task::Context;

    fn poll(watch: &Watch) -> Poll<io::Result<()>> {
        std::pin::pin!(watch.changed()).poll(&mut Context::from_waker(Waker::noop()))
    }

    #[test]
    fn file_watch_ignores_siblings_and_tracks_parent_replacement() {
        let tmp = tempfile::tempdir().expect("fixture");
        let root = tmp.path().canonicalize().expect("fixture path");
        let record = root.join("record.json");
        let watch = Watch::new().expect("watch");
        watch.file(&record).expect("record");
        watch.signal.paths(&[root.join("history.lock")]);
        assert!(poll(&watch).is_pending());
        watch.signal.paths(&[record]);
        assert!(matches!(poll(&watch), Poll::Ready(Ok(()))));
        watch.signal.paths(&[root]);
        assert!(matches!(poll(&watch), Poll::Ready(Ok(()))));
    }

    #[test]
    fn nearest_ancestor_then_new_snapshot_tracks_recreated_root() {
        let tmp = tempfile::tempdir().expect("fixture");
        let root = tmp.path().canonicalize().expect("fixture path");
        let tickets = root.join("checkout/tickets");
        let watch = Watch::new().expect("watch");
        watch.directory(&tickets).expect("ancestor");
        watch.signal.paths(&[root.join("checkout")]);
        assert!(matches!(poll(&watch), Poll::Ready(Ok(()))));
        fs::create_dir_all(&tickets).expect("tickets");
        let next = Watch::new().expect("new snapshot");
        next.directory(&tickets).expect("existing root");
        next.signal.paths(&[root.join("unrelated")]);
        assert!(poll(&next).is_pending());
        next.signal.paths(&[tickets.join("test.md")]);
        next.signal.paths(&[tickets]);
        assert!(matches!(poll(&next), Poll::Ready(Ok(()))));
        assert!(poll(&next).is_pending());
    }

    #[test]
    fn stream_failure_is_not_overwritten_by_later_events() {
        let watch = Watch::new().expect("watch");
        watch
            .signal
            .receive(Err(io::ErrorKind::PermissionDenied.into()));
        watch.signal.receive(Ok(()));
        assert!(
            matches!(poll(&watch), Poll::Ready(Err(e)) if e.kind() == io::ErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn a_burst_wakes_the_idle_reader_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        #[derive(Default)]
        struct Counter(AtomicUsize);
        impl std::task::Wake for Counter {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }
        let watch = Watch::new().expect("watch");
        let count = Arc::new(Counter::default());
        let waker = Waker::from(Arc::clone(&count));
        let mut cx = Context::from_waker(&waker);
        let mut changed = std::pin::pin!(watch.changed());
        assert!(changed.as_mut().poll(&mut cx).is_pending());
        // Drive the filter directly: native streams can deliver late setup
        // events even when the fixture is idle.
        let root = PathBuf::from("repo/tickets");
        watch
            .signal
            .0
            .lock()
            .expect("signal")
            .directories
            .insert(root.clone());
        for _ in 0..100 {
            watch
                .signal
                .paths(&[PathBuf::from("repo/other"), root.join("nested/log")]);
        }
        assert_eq!(count.0.load(Ordering::Relaxed), 0);
        assert!(changed.as_mut().poll(&mut cx).is_pending());
        for _ in 0..100 {
            watch.signal.paths(&[root.join("test.md")]);
        }
        assert_eq!(count.0.load(Ordering::Relaxed), 1);
        assert!(matches!(changed.poll(&mut cx), Poll::Ready(Ok(()))));
        assert!(poll(&watch).is_pending());
    }

    #[test]
    fn table_covers_every_pair() {
        for row in TABLE {
            for &state in row.from {
                assert_eq!(step(state, row.event), row.result);
            }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn overflow_during_snapshot_queues_a_rescan() {
        use notify::{EventKind, event::Flag};
        let watch = Watch::new().expect("watch");
        let dropped = notify::Event::new(EventKind::Other)
            .add_path(PathBuf::from("/unmatched"))
            .set_flag(Flag::Rescan);
        watch.signal.native(Ok(dropped));
        assert!(matches!(poll(&watch), Poll::Ready(Ok(()))));
        assert!(poll(&watch).is_pending());
    }
}
