//! Local window discovery and endpoint lifetime.
use std::{env, fs, io, os::unix::net::UnixStream, path::PathBuf};

pub type Connection = UnixStream;

/// # Errors
/// Fails if a bounded read cannot be arranged.
pub fn reader(stream: &Connection) -> io::Result<io::BufReader<&Connection>> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    Ok(io::BufReader::new(stream))
}

/// # Errors
/// Fails if a bounded write cannot be arranged.
pub fn writer(stream: &Connection) -> io::Result<impl io::Write + '_> {
    stream.set_write_timeout(Some(std::time::Duration::from_secs(5)))?;
    Ok(stream)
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
    let dir = runtime()?;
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
            .and_then(|name| name.strip_suffix(".sock"))
            && let Ok(id) = name.parse::<u32>()
            && pid.is_none_or(|p| p == id)
            && !file.file_type()?.is_symlink()
        {
            match UnixStream::connect(file.path()) {
                Ok(socket) => found.push((id, socket)),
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
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::UnixListener,
    };

    /// Hand off the accepted connection to a blocking worker. Keep the reply
    /// channel even when decoding fails so the client gets a protocol error.
    #[derive(Debug)]
    pub struct Incoming(Connection);
    impl Incoming {
        pub fn receive<T>(
            self,
            decode: impl FnOnce(&Connection) -> io::Result<T>,
        ) -> (Connection, io::Result<T>) {
            let request = self.0.set_nonblocking(false).and_then(|()| decode(&self.0));
            (self.0, request)
        }
    }

    #[derive(Debug)]
    pub struct Endpoint {
        listener: Async<UnixListener>,
        path: PathBuf,
    }
    impl Drop for Endpoint {
        fn drop(&mut self) {
            drop(fs::remove_file(&self.path));
        }
    }
    impl Endpoint {
        /// # Errors
        /// Fails if the window cannot bind its private socket.
        pub fn bind() -> io::Result<Self> {
            let root = runtime()?;
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&root)?;
            let path = root.join(format!("{}.sock", std::process::id()));
            // One window per process. A previous owner of this PID cannot be alive.
            if path
                .symlink_metadata()
                .is_ok_and(|m| m.file_type().is_socket())
            {
                fs::remove_file(&path)?;
            }
            let listener = Async::new(UnixListener::bind(&path)?)?;
            let endpoint = Self { listener, path };
            fs::set_permissions(&endpoint.path, fs::Permissions::from_mode(0o600))?;
            Ok(endpoint)
        }

        /// # Errors
        /// Returns the listener error if it stops accepting connections.
        pub async fn accept(&self) -> io::Result<Incoming> {
            loop {
                let (stream, _) = self.listener.accept().await?;
                if let Ok(stream) = stream.into_inner() {
                    return Ok(Incoming(stream));
                }
            }
        }
    }
}
