//! Local window discovery and endpoint lifetime.
use std::{env, fs, io, os::unix::net::UnixStream, path::PathBuf};

use std::time::{Duration, Instant};

/// One request and one reply. Partial transfers share a deadline, so a peer
/// cannot extend a frame indefinitely by sending one byte at a time.
#[derive(Debug)]
pub struct Connection {
    socket: UnixStream,
    reading: std::sync::OnceLock<Instant>,
    cap: std::sync::OnceLock<Duration>,
}

impl From<UnixStream> for Connection {
    fn from(socket: UnixStream) -> Self {
        Self {
            socket,
            reading: std::sync::OnceLock::new(),
            cap: std::sync::OnceLock::new(),
        }
    }
}

fn remaining(start: Instant, cap: Duration) -> io::Result<Option<Duration>> {
    let left = cap.saturating_sub(start.elapsed());
    if left.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    Ok(Some(left))
}

impl Connection {
    /// Caps how long reads may wait, counted from the first read. Without it
    /// reads wait up to ten seconds.
    #[must_use]
    pub fn with_read_cap(self, cap: Duration) -> Self {
        Self {
            cap: std::sync::OnceLock::from(cap),
            ..self
        }
    }

    fn bound_read(&self) -> io::Result<()> {
        let start = self.reading.get_or_init(Instant::now);
        let cap = self.cap.get().copied().unwrap_or(Duration::from_secs(10));
        let result = self.socket.set_read_timeout(remaining(*start, cap)?);
        // XNU sosetoptlock refuses options after shutdown, even if the reply
        // is still queued. Drain it and EOF without risking a blocking read.
        #[cfg(target_os = "macos")]
        if result
            .as_ref()
            .is_err_and(|e| e.kind() == io::ErrorKind::InvalidInput)
        {
            return self.socket.set_nonblocking(true);
        }
        result
    }
}

impl io::Read for &Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.bound_read()?;
        (&self.socket).read(buf)
    }
}

struct FrameWriter<'a> {
    socket: &'a UnixStream,
    start: Instant,
    header: bool,
    left: usize,
    body_limit: usize,
}

impl io::Write for FrameWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // Wire writes a newline-terminated JSON header followed by a separate body.
        if buf.len() > self.left {
            return Err(io::Error::other("oversized window message"));
        }
        self.socket
            .set_write_timeout(remaining(self.start, Duration::from_secs(5))?)?;
        let n = self.socket.write(buf)?;
        self.left = self.left.saturating_sub(n);
        if self.header && n == buf.len() && buf.ends_with(b"\n") {
            self.header = false;
            self.left = self.body_limit;
        }
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

/// # Errors
/// Fails if a bounded read cannot be arranged.
pub fn reader(stream: &Connection) -> io::Result<io::BufReader<&Connection>> {
    stream.bound_read()?;
    Ok(io::BufReader::new(stream))
}

/// # Errors
/// Fails if a bounded write cannot be arranged.
pub fn writer(stream: &Connection) -> io::Result<impl io::Write + '_> {
    writer_with_body_limit(stream, 256 * 1024 * 1024)
}

/// Set the exact body budget for a length-prefixed frame without changing its header limit.
/// # Errors
/// Fails if a bounded write cannot be arranged.
pub fn writer_with_body_limit(
    stream: &Connection,
    body_limit: usize,
) -> io::Result<impl io::Write + '_> {
    stream
        .socket
        .set_write_timeout(Some(Duration::from_secs(5)))?;
    Ok(FrameWriter {
        socket: &stream.socket,
        start: Instant::now(),
        header: true,
        left: 16384,
        body_limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn drain_reply_and_eof_after_peer_has_closed() {
        use std::io::Read;
        let (socket, mut peer) = UnixStream::pair().expect("pair");
        peer.write_all(b"header\nbody").expect("reply");
        drop(peer);
        let socket = Connection::from(socket);
        let mut bytes = Vec::new();
        reader(&socket)
            .expect("reader")
            .read_to_end(&mut bytes)
            .expect("drain");
        assert_eq!(bytes, b"header\nbody");
    }

    #[test]
    fn unread_body_times_out() {
        let (socket, peer) = UnixStream::pair().expect("pair");
        let socket = Connection::from(socket);
        let mut output = writer(&socket).expect("writer");
        output.write_all(b"{}\n").expect("header");
        let (done, wait) = std::sync::mpsc::channel();
        let reader = std::thread::spawn(move || {
            let received = wait.recv_timeout(Duration::from_secs(10));
            drop(peer);
            received.expect("writer must finish before peer closes");
        });
        let error = output
            .write_all(&vec![0; 8 * 1024 * 1024])
            .expect_err("timeout");
        done.send(()).expect("bounded write");
        reader.join().expect("reader");
        assert!(matches!(
            error.kind(),
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
        ));
    }

    #[test]
    fn reject_headers_larger_than_the_wire_reader_accepts() {
        let (socket, _peer) = UnixStream::pair().expect("pair");
        let mut frame = vec![b'x'; 16384];
        frame.push(b'\n');
        assert!(
            writer(&Connection::from(socket))
                .expect("writer")
                .write_all(&frame)
                .is_err()
        );
    }
}

#[cfg(any(target_os = "macos", test))]
mod darwin;

/// # Errors
/// Fails if the Darwin runtime directory cannot be found or verified as private.
#[cfg(target_os = "macos")]
pub fn runtime() -> io::Result<PathBuf> {
    darwin::runtime(env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
}

/// # Errors
/// Requires an absolute runtime directory.
#[cfg(not(target_os = "macos"))]
pub fn runtime() -> io::Result<PathBuf> {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("docket"))
        .ok_or_else(|| io::Error::other("no running docket window: set XDG_RUNTIME_DIR"))
}

/// # Errors
/// Fails if discovery or connection fails, or the selection is ambiguous.
pub fn connect(pid: Option<u32>) -> io::Result<(u32, Connection)> {
    discover(pid)?.ok_or_else(|| io::Error::other("no running docket window; start docket ui"))
}

/// # Errors
/// Fails on ambiguous selection or discovery errors, not on absence.
pub fn discover(pid: Option<u32>) -> io::Result<Option<(u32, Connection)>> {
    discover_in(runtime()?, pid, ".sock")
}

/// Find the unique local pairing courier endpoint, not the automation socket.
/// # Errors
/// Fails if no unique pairing window is listening or discovery fails.
pub fn connect_pairing() -> io::Result<Connection> {
    discover_in(runtime()?, None, ".pair.sock")?
        .map(|(_, connection)| connection)
        .ok_or_else(|| io::ErrorKind::Unsupported.into())
}

/// Read one pairing courier frame, bounded before decoding.
/// # Errors
/// Refuses incomplete or oversized frames and read failures.
pub fn read_pairing(stream: &Connection, limit: usize) -> io::Result<Vec<u8>> {
    use io::{BufRead as _, Read as _};
    let mut reader = reader(stream)?.take(
        u64::try_from(limit)
            .map_err(io::Error::other)?
            .saturating_add(8),
    );
    let mut line = Vec::new();
    if reader.read_until(b'\n', &mut line)? != 7 || line != b"pair/1\n" {
        return Err(io::ErrorKind::InvalidData.into());
    }
    line.clear();
    reader.read_until(b'\n', &mut line)?;
    if line.pop() != Some(b'\n') || line.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(line)
}

/// # Errors
/// Refuses invalid pairing frames or write failures.
pub fn write_pairing(stream: &Connection, bytes: &[u8], limit: usize) -> io::Result<()> {
    use io::Write as _;
    if bytes.len() > limit || bytes.contains(&b'\n') {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut writer = writer(stream)?;
    writer.write_all(b"pair/1\n")?;
    writer.write_all(bytes)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn discover_in(
    dir: PathBuf,
    pid: Option<u32>,
    suffix: &str,
) -> io::Result<Option<(u32, Connection)>> {
    let mut found = Vec::new();
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    for file in entries {
        let file = file?;
        if let Some(name) = file
            .file_name()
            .to_str()
            .and_then(|name| name.strip_suffix(suffix))
            && let Ok(id) = name.parse::<u32>()
            && pid.is_none_or(|p| p == id)
            && !file.file_type()?.is_symlink()
        {
            match UnixStream::connect(file.path()) {
                Ok(socket) => found.push((id, Connection::from(socket))),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                    ) => {}
                Err(e) => return Err(e),
            }
        }
    }
    if found.len() > 1 {
        return Err(io::Error::other(format!(
            "multiple windows; set DOCKET_WINDOW_PID to one of {:?}",
            found.iter().map(|(id, _)| id).collect::<Vec<_>>()
        )));
    }
    Ok(found.pop())
}

#[cfg(feature = "window")]
pub use server::{Endpoint, Incoming};

#[cfg(feature = "window")]
mod server {
    use super::{Connection, PathBuf, fs, io, runtime};
    use async_io::Async;
    use std::os::unix::{
        fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt},
        net::UnixListener,
    };
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Hand off the accepted connection to a blocking worker. Keep the reply
    /// channel even when decoding fails so the client gets a protocol error.
    #[derive(Debug)]
    pub struct Incoming(Connection);
    impl Incoming {
        pub fn receive<T>(
            self,
            decode: impl FnOnce(&Connection) -> io::Result<T>,
        ) -> (Connection, io::Result<T>) {
            let request = self
                .0
                .socket
                .set_nonblocking(false)
                .and_then(|()| decode(&self.0));
            (self.0, request)
        }
    }

    #[derive(Debug)]
    pub struct Endpoint {
        listener: Async<UnixListener>,
        path: PathBuf,
        identity: (u64, u64),
        unlinked: AtomicBool,
    }
    impl Drop for Endpoint {
        fn drop(&mut self) {
            self.unlink();
        }
    }
    impl Endpoint {
        /// # Errors
        /// Fails if the window cannot bind its private socket.
        pub fn bind() -> io::Result<Self> {
            Self::bind_in(&runtime()?, ".sock")
        }

        /// Bind the separate pairing courier endpoint from the protected window.
        /// # Errors
        /// Fails if the socket cannot be bound.
        pub fn bind_pairing() -> io::Result<Self> {
            Self::bind_in(&runtime()?, ".pair.sock")
        }

        fn bind_in(root: &std::path::Path, suffix: &str) -> io::Result<Self> {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(root)?;
            let path = root.join(format!("{}{suffix}", std::process::id()));
            // One window per process. A previous owner of this PID cannot be alive.
            if path
                .symlink_metadata()
                .is_ok_and(|m| m.file_type().is_socket())
            {
                fs::remove_file(&path)?;
            }
            let listener = Async::new(UnixListener::bind(&path)?)?;
            let metadata = path.symlink_metadata()?;
            let endpoint = Self {
                listener,
                path,
                identity: (metadata.dev(), metadata.ino()),
                unlinked: AtomicBool::new(false),
            };
            fs::set_permissions(&endpoint.path, fs::Permissions::from_mode(0o600))?;
            Ok(endpoint)
        }

        fn unlink(&self) {
            if !self.unlinked.load(Ordering::Relaxed)
                && self
                    .path
                    .symlink_metadata()
                    .is_ok_and(|m| m.file_type().is_socket() && (m.dev(), m.ino()) == self.identity)
                && fs::remove_file(&self.path).is_ok()
            {
                self.unlinked.store(true, Ordering::Relaxed);
            }
        }

        /// `AppKit` can terminate without dropping the detached accept loop.
        pub fn unlink_on_quit(self: &Arc<Self>, cx: &gpui::App) {
            let weak = Arc::downgrade(self);
            cx.on_app_quit(move |_| {
                if let Some(endpoint) = weak.upgrade() {
                    endpoint.unlink();
                }
                std::future::ready(())
            })
            .detach();
        }

        /// # Errors
        /// Returns the listener error if it stops accepting connections.
        pub async fn accept(&self) -> io::Result<Incoming> {
            loop {
                let (stream, _) = self.listener.accept().await?;
                if let Ok(stream) = stream.into_inner() {
                    return Ok(Incoming(Connection::from(stream)));
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::os::unix::net::UnixStream;

        #[test]
        fn stale_pid_is_replaced_and_failed_decode_does_not_stop_accept() {
            use std::io::{Read, Write};
            let dir = tempfile::Builder::new()
                .permissions(fs::Permissions::from_mode(0o700))
                .tempdir()
                .expect("runtime");
            let path = dir.path().join(format!("{}.sock", std::process::id()));
            drop(UnixListener::bind(&path).expect("stale PID"));
            let endpoint = Endpoint::bind_in(dir.path(), ".sock").expect("replace");
            assert_eq!(path.metadata().expect("mode").mode() & 0o777, 0o600);
            for frame in *b"?S" {
                let mut peer = UnixStream::connect(&path).expect("connect");
                peer.write_all(&[frame]).expect("send");
                let incoming = async_io::block_on(endpoint.accept()).expect("accept");
                let (_socket, result) = incoming.receive(|socket| {
                    let mut byte = [0];
                    super::super::reader(socket)?.read_exact(&mut byte)?;
                    if byte != *b"S" {
                        return Err(io::Error::other("bad request"));
                    }
                    Ok(())
                });
                assert_eq!(result.is_ok(), frame == b'S');
            }
        }

        #[test]
        fn quit_unlinks_before_the_listener_drops_and_relaunch_survives_old_drop() {
            let dir = tempfile::tempdir().expect("runtime");
            let endpoint = Arc::new(Endpoint::bind_in(dir.path(), ".sock").expect("bind"));
            let app = gpui::TestAppContext::single();
            app.update(|cx| {
                endpoint.unlink_on_quit(cx);
                cx.shutdown();
            });
            assert!(!endpoint.path.exists());
            let next = Endpoint::bind_in(dir.path(), ".sock").expect("relaunch");
            drop(endpoint);
            assert!(UnixStream::connect(&next.path).is_ok());
            let path = next.path.clone();
            drop(next);
            assert!(!path.exists());
        }

        #[test]
        fn old_listener_leaves_a_replacement_socket_alone() {
            let dir = tempfile::tempdir().expect("runtime");
            let old = Endpoint::bind_in(dir.path(), ".sock").expect("bind");
            let next = Endpoint::bind_in(dir.path(), ".sock").expect("replace");
            drop(old);
            assert!(UnixStream::connect(&next.path).is_ok());
        }
    }
}
