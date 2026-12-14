//! Descriptor walk for macOS, exercised on Linux in tests too.
use rustix::fs::{Mode, OFlags, open, openat};
use std::{ffi::OsStr, fs::File, io, os::unix::ffi::OsStrExt, path::Path};

/// # Errors
/// Rejects escapes, links and anything but a regular file.
pub fn open_beneath(root: &Path, path: &Path) -> io::Result<File> {
    let file = entry(root, path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok(file)
}

/// Evidence routing also needs to identify directories, including `.`.
/// # Errors
/// Rejects escapes, links and special files.
pub fn metadata_beneath(root: &Path, path: &Path) -> io::Result<std::fs::Metadata> {
    let meta = entry(root, path)?.metadata()?;
    if !meta.is_file() && !meta.is_dir() {
        return Err(io::Error::other("not a file or directory"));
    }
    Ok(meta)
}

fn entry(root: &Path, path: &Path) -> io::Result<File> {
    if path.is_absolute() || path.as_os_str().is_empty() {
        return Err(io::Error::other("expected a relative path"));
    }
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let mut dir = open(root, flags | OFlags::DIRECTORY, Mode::empty())?;
    // Keep trailing slashes and dots: `file/.` must require a directory.
    let mut parts = path.as_os_str().as_bytes().split(|&b| b == b'/').peekable();
    while let Some(part) = parts.next() {
        match part {
            b"" | b"." => continue,
            b".." => return Err(io::Error::other("parent traversal is not allowed")),
            _ => {}
        }
        let mut options = flags;
        if parts.peek().is_some() {
            options |= OFlags::DIRECTORY;
        }
        dir = openat(&dir, OsStr::from_bytes(part), options, Mode::empty())?;
    }
    Ok(File::from(dir))
}

#[cfg(test)]
mod tests {
    use super::open_beneath;
    use std::{
        fs,
        io::{self, Write},
        os::unix::fs::symlink,
        path::Path,
        process::Command,
        sync::mpsc,
        thread,
        time::Duration,
    };

    #[test]
    fn refuses_non_documents() {
        let root = tempfile::tempdir().expect("fixture");
        fs::create_dir(root.path().join("docs")).expect("folder");
        for name in ["docs", "."] {
            assert!(
                super::metadata_beneath(root.path(), Path::new(name))
                    .expect("folder")
                    .is_dir()
            );
        }
        for name in ["docs", ".", ""] {
            assert!(
                open_beneath(root.path(), Path::new(name)).is_err(),
                "{name}"
            );
        }
    }

    #[test]
    fn refuses_fifo_without_a_writer() {
        let root = tempfile::tempdir().expect("fixture");
        assert!(
            Command::new("mkfifo")
                .arg(root.path().join("pipe"))
                .status()
                .expect("mkfifo")
                .success()
        );
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            drop(tx.send(open_beneath(root.path(), Path::new("pipe"))));
        });
        assert!(
            rx.recv_timeout(Duration::from_secs(5))
                .expect("FIFO blocked")
                .is_err()
        );
    }

    fn write(path: &Path, bytes: &[u8]) {
        fs::File::create_new(path)
            .expect("fixture file")
            .write_all(bytes)
            .expect("write fixture");
    }

    #[test]
    fn rejects_escapes_and_links() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path().join("repo");
        fs::create_dir(&root).expect("repo");
        write(&dir.path().join("outside"), b"outside");
        write(&root.join("inside"), b"inside");
        symlink("..", root.join("link")).expect("intermediate link");
        symlink("inside", root.join("alias")).expect("final link");
        for name in ["../outside", "link/outside", "alias", "inside/.", "inside/"] {
            assert!(open_beneath(&root, Path::new(name)).is_err(), "{name}");
        }
        assert!(open_beneath(&root, &root.join("inside")).is_err());
    }

    #[test]
    fn swapping_a_directory_for_a_link_never_exposes_outside_bytes() {
        let fixture = tempfile::tempdir().expect("fixture");
        let root = fixture.path().join("repo");
        let docs = root.join("docs");
        let parked = root.join("parked");
        fs::create_dir_all(&docs).expect("docs");
        write(&docs.join("brief"), b"inside");
        write(&fixture.path().join("brief"), b"outside");
        let read = || open_beneath(&root, Path::new("docs/brief"));
        let pinned = read().expect("initial file");
        let start = std::sync::Barrier::new(2);
        thread::scope(|scope| {
            let writer = scope.spawn(|| -> io::Result<()> {
                start.wait();
                for _ in 0..256 {
                    fs::rename(&docs, &parked)?;
                    symlink("..", &docs)?;
                    thread::yield_now();
                    fs::remove_file(&docs)?;
                    fs::rename(&parked, &docs)?;
                }
                Ok(())
            });
            start.wait();
            for _ in 0..2048 {
                if let Ok(file) = read() {
                    assert_eq!(io::read_to_string(file).expect("read"), "inside");
                }
            }
            writer.join().expect("swapper").expect("swap");
        });
        assert_eq!(
            io::read_to_string(pinned).expect("read pinned file"),
            "inside"
        );
        assert_eq!(
            io::read_to_string(read().expect("restored file")).expect("read"),
            "inside"
        );
    }

    #[test]
    fn reads_nested_document() {
        let root = tempfile::tempdir().expect("fixture");
        fs::create_dir(root.path().join("docs")).expect("docs");
        write(&root.path().join("docs/brief.md"), b"inside");
        let file = open_beneath(root.path(), Path::new("docs/brief.md")).expect("document");
        assert_eq!(io::read_to_string(file).expect("read"), "inside");
    }
}
