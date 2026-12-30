#[cfg(test)]
mod tests {
    use docket_wire::{Reply, Request, WindowState};
    use std::os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::UnixListener,
    };
    use std::process::Command;

    fn runtime() -> tempfile::TempDir {
        let dir = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()
            .expect("private runtime");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(dir.path().join("docket"))
            .expect("private sockets");
        dir
    }

    fn ui(dir: &tempfile::TempDir) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .env("XDG_RUNTIME_DIR", dir.path())
            .env_remove("DOCKET_WINDOW_PID")
            .arg("ui");
        command
    }

    #[cfg(feature = "window")]
    #[test]
    fn swipe_log_reads_private_state_without_a_window_or_config() {
        use std::io::Write;
        let dir = runtime();
        let mut cmd = ui(&dir);
        cmd.env("XDG_STATE_HOME", dir.path()).arg("--swipe-log");
        let empty = cmd.output().expect("empty log");
        assert!(empty.status.success(), "{empty:?}");
        assert_eq!(empty.stdout, b"");
        let path = dir.path().join("docket/swipes.log");
        std::fs::File::create_new(&path)
            .expect("fixture")
            .write_all(b"swipe phase=E Back\n")
            .expect("sample");
        let result = cmd.output().expect("read log");
        assert!(result.status.success());
        assert_eq!(result.stdout, b"swipe phase=E Back\n");
    }

    #[test]
    fn machine_is_not_a_window_option() {
        let dir = runtime();
        let help = ui(&dir).arg("--help").output().expect("help");
        assert!(help.status.success());
        assert!(
            !std::str::from_utf8(&help.stdout)
                .expect("help is UTF-8")
                .contains("--machine")
        );
        let launch = ui(&dir)
            .args(["--machine", "other"])
            .output()
            .expect("launch");
        assert!(!launch.status.success());
        assert!(
            std::str::from_utf8(&launch.stderr)
                .expect("error output is UTF-8")
                .contains("--machine")
        );
    }

    #[cfg(feature = "window")]
    #[test]
    fn reuse_reports_focus_refusal() {
        let dir = runtime();
        let config = dir.path().join("docket/config.toml");
        std::fs::File::create_new(config).expect("config");
        let pid = u32::MAX;
        let listener =
            UnixListener::bind(dir.path().join(format!("docket/{pid}.sock"))).expect("bind");
        let server = std::thread::spawn(move || {
            let socket = listener.accept().expect("accept").0.into();
            let (request, format) = docket_wire::read_request(&socket).expect("request");
            assert!(matches!(request, Request::State));
            docket_wire::write_reply(
                &socket,
                format,
                &Reply::State(Box::new(WindowState {
                    pid,
                    machine: "Local".into(),
                    ..WindowState::default()
                })),
                &[],
            )
            .expect("state");
        });
        let result = ui(&dir)
            .env("XDG_CONFIG_HOME", dir.path())
            .env_remove("HYPRLAND_INSTANCE_SIGNATURE")
            .output()
            .expect("launch");
        assert!(result.status.success(), "{:?}", result.stderr);
        assert_eq!(result.stdout, b"A docket window is already open.\n");
        server.join().expect("server");
    }

    #[test]
    fn rejects_state_from_another_pid() {
        let dir = runtime();
        let listener = UnixListener::bind(dir.path().join("docket/42.sock")).expect("bind");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            let socket = socket.into();
            let (request, format) = docket_wire::read_request(&socket).expect("request");
            assert!(matches!(request, Request::State));
            docket_wire::write_reply(
                &socket,
                format,
                &Reply::State(Box::new(WindowState {
                    pid: 43,
                    ..WindowState::default()
                })),
                &[],
            )
            .expect("reply");
        });
        let result = ui(&dir).arg("state").output().expect("state");
        server.join().expect("server");
        assert!(!result.status.success());
        assert!(
            std::str::from_utf8(&result.stderr)
                .expect("stderr")
                .contains("unexpected window reply")
        );
    }

    #[test]
    fn returns_the_entire_large_window_state() {
        let dir = runtime();
        let listener = UnixListener::bind(dir.path().join("docket/42.sock")).expect("bind");
        let screen = "界".repeat(20_000);
        let sent = screen.clone();
        let server = std::thread::spawn(move || {
            let socket = listener.accept().expect("accept").0.into();
            let (request, format) = docket_wire::read_request(&socket).expect("request");
            assert!(matches!(request, Request::State));
            docket_wire::write_reply(
                &socket,
                format,
                &Reply::State(Box::new(WindowState {
                    pid: 42,
                    screen: sent,
                    ..WindowState::default()
                })),
                &[],
            )
        });
        let result = ui(&dir).arg("state").output().expect("state");
        let written = server.join().expect("server");
        assert!(result.status.success(), "{result:?}; write: {written:?}");
        let state: WindowState = serde_json::from_slice(&result.stdout).expect("state JSON");
        assert_eq!(state.screen, screen);
    }

    #[test]
    fn refuses_more_than_two_journal_segments() {
        let dir = runtime();
        let listener = UnixListener::bind(dir.path().join("docket/42.sock")).expect("bind");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            let socket = socket.into();
            assert!(matches!(
                docket_wire::read::<Request>(&socket).expect("request").0,
                Request::Events { .. }
            ));
            docket_wire::write(
                &socket,
                &Reply::Events(docket_wire::Cursor {
                    inode: 1,
                    offset: 0,
                }),
                &vec![b'x'; 8 * 1024 * 1024 + 1],
            )
            .expect("reply");
        });
        let result = ui(&dir).arg("events").output().expect("events");
        server.join().expect("server");
        assert!(!result.status.success());
        assert_eq!(result.stdout.len(), 0);
    }

    #[test]
    fn only_live_sockets_count_and_selection_is_explicit() {
        let dir = runtime();
        let root = dir.path().join("docket");
        drop(UnixListener::bind(root.join("17.sock")).expect("stale"));
        let first_path = root.join("18.sock");
        let first = UnixListener::bind(&first_path).expect("first");
        let second = UnixListener::bind(root.join("19.sock")).expect("second");
        std::os::unix::fs::symlink("19.sock", root.join("20.sock")).expect("alias");
        let result = ui(&dir)
            .args(["send", "graph"])
            .output()
            .expect("ambiguous");
        let error = std::str::from_utf8(&result.stderr).expect("stderr");
        assert!(!result.status.success());
        assert!(
            error.contains("DOCKET_WINDOW_PID") && error.contains("18") && error.contains("19"),
            "{error}"
        );
        assert!(!error.contains("17") && !error.contains("20"));
        drop(first.accept().expect("first probe"));
        drop(second.accept().expect("second probe"));
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (socket, _) = second.accept().expect("accept");
                let socket = socket.into();
                let (request, format) = docket_wire::read_request(&socket).expect("request");
                assert!(matches!(
                    request,
                    Request::Send(docket_wire::Action::Graph(None))
                ));
                docket_wire::write_reply(
                    &socket,
                    format,
                    &Reply::State(Box::new(WindowState {
                        pid: 19,
                        ..WindowState::default()
                    })),
                    &[],
                )
                .expect("reply");
            }
        });
        assert!(
            ui(&dir)
                .env("DOCKET_WINDOW_PID", "19")
                .args(["send", "graph"])
                .output()
                .expect("selected")
                .status
                .success()
        );
        // A concurrent fork can keep the listener open until exec closes its inherited fd.
        let inherited = first.try_clone().expect("duplicate listener");
        std::fs::remove_file(&first_path).expect("unlink retired listener");
        drop(first);
        let result = ui(&dir)
            .args(["send", "graph"])
            .output()
            .expect("only live");
        drop(inherited);
        assert!(
            result.status.success(),
            "{}",
            std::str::from_utf8(&result.stderr).expect("stderr")
        );
        server.join().expect("server");
        assert!(root.join("17.sock").exists());
    }

    #[test]
    fn malformed_and_unterminated_requests_fail_before_a_valid_frame() {
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        for bytes in [b"not json\n".as_slice(), b"\"state\"", b"\"state\"\n"] {
            let (mut peer, socket) = UnixStream::pair().expect("pair");
            peer.write_all(bytes).expect("request");
            drop(peer);
            let socket = socket.into();
            let result = docket_wire::read::<Request>(&socket);
            assert_eq!(
                matches!(result, Ok((Request::State, _))),
                bytes == b"\"state\"\n"
            );
        }
    }

    #[test]
    fn silent_peer_times_out() {
        let dir = runtime();
        let listener = UnixListener::bind(dir.path().join("docket/42.sock")).expect("bind");
        let (done, wait) = std::sync::mpsc::channel();
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("accept");
            let received = wait.recv_timeout(std::time::Duration::from_secs(16));
            drop(socket);
            received.expect("CLI must finish before peer closes");
        });
        let result = ui(&dir).arg("state").output().expect("state");
        done.send(()).expect("bounded read");
        server.join().expect("server");
        assert!(!result.status.success());
    }
}
