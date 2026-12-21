#![cfg(unix)]

#[cfg(test)]
mod tests {
    use docket_core::pull::signed::{
        DeploymentGate, MemoryKeyProvider, TrustStore,
        exchange::{Approver, Courier, Identity, Now, Progress, Recorder, Scope},
        exchange_wire::{self as wire, Call, Greeting, Hello, Request},
    };
    use docket_platform::control;
    use std::{
        collections::BTreeSet,
        fs,
        io::{self, Write as _},
        os::unix::{fs::DirBuilderExt, net::UnixListener},
        path::{Path, PathBuf},
        process::{Command, Stdio},
        sync::{Arc, Mutex},
        thread,
    };

    struct FarCommand(PathBuf);

    impl Courier for FarCommand {
        fn send(&self, request: &[u8]) -> io::Result<Vec<u8>> {
            let mut child = Command::new(env!("CARGO_BIN_EXE_docket"))
                .args(["remote", "pair", "--json"])
                .env_clear()
                .env("HOME", &self.0)
                .env("XDG_RUNTIME_DIR", self.0.join("run"))
                .current_dir(&self.0)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            child
                .stdin
                .take()
                .ok_or_else(|| io::Error::other("missing child stdin"))?
                .write_all(request)?;
            let output = child.wait_with_output()?;
            if !output.status.success() {
                return Err(io::Error::other(
                    String::from_utf8(output.stderr).map_err(io::Error::other)?,
                ));
            }
            Ok(output.stdout)
        }
    }

    fn identity(name: &str) -> Identity {
        Identity {
            name: name.into(),
            endpoint_id: format!("scratch-{name}"),
        }
    }

    #[test]
    fn far_pair_command_is_unavailable_without_a_live_pairing_endpoint() {
        let root = tempfile::tempdir().expect("scratch");
        let hello = Request {
            v: 1,
            store: "right".into(),
            call: Call::Hello(Hello {}),
        };
        let bytes = FarCommand(root.path().to_owned())
            .send(&wire::encode(&hello).expect("hello"))
            .expect("reply");
        let refused =
            wire::unpack::<Greeting>(&hello, &bytes).expect_err("no enabled recording window");
        assert_eq!(refused.kind(), io::ErrorKind::Unsupported);
        assert!(!root.path().join(".local").exists());
    }

    fn serve(
        root: &Path,
        recorder: &Arc<Mutex<Recorder>>,
        scope: &Scope,
        now: Now,
    ) -> thread::JoinHandle<()> {
        let sockets = root.join("run/docket");
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&sockets)
            .expect("private socket directory");
        let listener = UnixListener::bind(sockets.join("123.pair.sock")).expect("pairing socket");
        let recorder = Arc::clone(recorder);
        let scope = scope.clone();
        thread::spawn(move || {
            // hello, offer, reveal, possess, commit, status. No other command is expected.
            for _ in 0..6 {
                let (socket, _) = listener.accept().expect("client");
                let connection = control::Connection::from(socket);
                let request =
                    control::read_pairing(&connection, wire::LIMIT).expect("framed request");
                let reply = recorder
                    .lock()
                    .expect("recording window")
                    .receive(&request, &scope, now)
                    .expect("wire reply");
                control::write_pairing(&connection, &reply, wire::LIMIT).expect("framed response");
            }
        })
    }

    #[test]
    fn far_pair_command_carries_two_window_consents_into_independent_stores() {
        let root = tempfile::tempdir().expect("scratch");
        let gate = DeploymentGate::verified_for_provider("scratch memory provider");
        let app_trust = TrustStore::new(root.path().join("approving"));
        let rec_trust = TrustStore::new(root.path().join("recording"));
        let scope = Scope {
            store: "recording-store".into(),
            tracked: BTreeSet::from(["tracked-project".into()]),
        };
        let recorder = Arc::new(Mutex::new(
            Recorder::new(
                &gate,
                identity("recording"),
                Arc::new(MemoryKeyProvider::new()),
                rec_trust.clone(),
            )
            .expect("recording endpoint"),
        ));
        let now = Now::sample();
        let server = serve(root.path(), &recorder, &scope, now);
        let mut app = Approver::new(
            &gate,
            identity("approving"),
            Arc::new(MemoryKeyProvider::new()),
            app_trust.clone(),
            scope.store.clone(),
            Arc::new(FarCommand(root.path().to_owned())),
        )
        .expect("approving endpoint");
        let comparison = app
            .begin(vec!["tracked-project".into()], now)
            .expect("exchanged contributions");
        let peer = recorder
            .lock()
            .expect("recording window")
            .incoming(now.monotonic)
            .expect("recording comparison");
        assert_eq!(peer.code, comparison.code);
        assert_eq!(
            (&*peer.approving, &*comparison.recording),
            ("approving", "recording")
        );
        assert_eq!(
            app.confirm(&comparison.target, now)
                .expect("first owner click"),
            Progress::Comparing
        );
        assert_eq!(rec_trust.list().expect("recording trust"), []);
        assert_eq!(app_trust.list().expect("approving trust"), []);
        recorder
            .lock()
            .expect("recording window")
            .confirm_local(&peer.target, &scope, now)
            .expect("second owner click");
        assert!(matches!(
            app.status(&comparison.target, now),
            Ok(Progress::Paired { .. })
        ));
        server.join().expect("courier server");
        let app_records = app_trust.list().expect("approving trust");
        let rec_records = rec_trust.list().expect("recording trust");
        assert_eq!(app_records.len(), 1);
        assert_eq!(rec_records.len(), 1);
        assert_eq!(app_records[0].transcript_id, rec_records[0].transcript_id);
        assert_eq!(app_records[0].epoch, rec_records[0].epoch);
    }
}
