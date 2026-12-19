//! The CLI's revision probe reaches the window before most commands. A window
//! that accepts and never answers must not hold the command up.
mod support;

#[cfg(test)]
mod tests {
    use super::support;

    use std::{
        io::Write,
        os::unix::{fs::DirBuilderExt, net::UnixListener},
        process::Command,
        time::{Duration, Instant},
    };

    fn private_runtime() -> tempfile::TempDir {
        use std::os::unix::fs::PermissionsExt;
        tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()
            .expect("private runtime")
    }

    #[test]
    fn silent_window_adds_at_most_the_probe_bound() {
        let dir = private_runtime();
        let root = dir.path().join("docket");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .expect("docket");
        let listener = UnixListener::bind(root.join("42.sock")).expect("bind");
        // Accept and hold the connection open without ever replying.
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });
        // A scratch repo under the sandbox, so `ready` never reads the checkout
        // the test runs from (its question store lives in the git common dir).
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).expect("repo");
        assert!(
            Command::new("git")
                .current_dir(&repo)
                .args(["init", "-q"])
                .status()
                .expect("git")
                .success()
        );
        std::fs::create_dir(repo.join("tickets")).expect("tickets");
        std::fs::File::create_new(repo.join("docket.toml"))
            .expect("config")
            .write_all(b"prefix = 'app'\n")
            .expect("prefix");
        let started = Instant::now();
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(&repo)
            .envs(support::sandbox(dir.path()))
            .env("DOCKET_WINDOW_PID", "42")
            .arg("ready")
            .output()
            .expect("version");
        let elapsed = started.elapsed();
        server.join().expect("server");
        assert!(output.status.success(), "{output:?}");
        // The probe waits at most 100 ms; allow generous slack for process start-up.
        assert!(
            elapsed < Duration::from_millis(1000),
            "command took {elapsed:?} with a silent window"
        );
        assert!(
            !std::str::from_utf8(&output.stderr)
                .unwrap_or("")
                .contains("older than this CLI"),
            "{}",
            std::str::from_utf8(&output.stderr).unwrap_or("<non-utf8 stderr>")
        );
    }
}
