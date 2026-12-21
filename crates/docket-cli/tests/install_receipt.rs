#[cfg(test)]
mod tests {
    use docket_wire::{Reply, Request, SOURCE_SHA, WindowState};
    use std::{
        fs,
        io::Write,
        os::unix::{
            fs::{DirBuilderExt, PermissionsExt},
            net::UnixListener,
        },
        path::Path,
        process::{Command, Output},
    };

    const OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const READ: &[&str] = &["install-receipt", "--json"];

    fn receipt(version: u8, generation: u64, sha: &str) -> String {
        format!(r#"{{"version":{version},"generation":{generation},"source_sha":"{sha}"}}"#)
    }

    fn fixture(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("fixture")
            .write_all(text.as_bytes())
            .expect("receipt");
    }

    fn refused(out: &Output, reason: &str) {
        assert!(!out.status.success(), "{out:?}");
        assert!(
            std::str::from_utf8(&out.stderr)
                .expect("diagnostic")
                .contains(reason),
            "{out:?}"
        );
    }

    fn home() -> tempfile::TempDir {
        let dir = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .expect("home");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(dir.path().join("docket"))
            .expect("runtime");
        fs::create_dir_all(dir.path().join("data/docket")).expect("data");
        dir
    }

    fn run(home: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(home)
            .env_clear()
            .env("HOME", home)
            .env("XDG_RUNTIME_DIR", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("DOCKET_SOURCE_SHA", OLD)
            .args(args)
            .output()
            .expect("run CLI")
    }

    fn window(home: &Path, sha: Option<&str>) -> std::thread::JoinHandle<()> {
        let pid = std::process::id();
        let path = home.join(format!("docket/{pid}.sock"));
        let listener = UnixListener::bind(&path).expect("bind");
        let state = WindowState {
            pid,
            source_sha: sha.map(str::to_owned),
            screen: "x".repeat(20_000),
            ..WindowState::default()
        };
        std::thread::spawn(move || {
            let socket = listener.accept().expect("accept").0.into();
            let (request, format) = docket_wire::read_request(&socket).expect("request");
            assert!(matches!(request, Request::State));
            docket_wire::write_reply(&socket, format, &Reply::State(Box::new(state)), &[])
                .expect("state");
            fs::remove_file(path).expect("close window");
        })
    }

    #[test]
    fn publisher_requires_a_stamped_cli_and_matching_live_window() {
        let dir = home();
        let home = dir.path();
        let path = home.join("data/docket/install-receipt.json");
        assert!(!run(home, READ).status.success());
        let previous = receipt(1, 17, OLD);
        fixture(&path, &previous);
        let sha = SOURCE_SHA.unwrap_or(OLD);
        let publish = ["install-receipt", "publish", sha];
        // No running window; neither the checkout nor a runtime env var is proof.
        assert!(!run(home, &publish).status.success());
        assert_eq!(fs::read_to_string(&path).expect("unchanged"), previous);
        assert_eq!(run(home, READ).stdout, format!("{previous}\n").as_bytes());
        refused(
            &run(home, &["install-receipt", "publish", OLD]),
            "installed CLI",
        );
        if SOURCE_SHA.is_none() {
            return;
        }
        for reported in [None, Some(OLD)] {
            let server = window(home, reported);
            refused(&run(home, &publish), "running window");
            server.join().expect("server");
            assert_eq!(fs::read_to_string(&path).expect("unchanged"), previous);
        }
        for generation in [18, 18, 1] {
            if generation == 1 {
                fs::remove_file(&path).expect("fresh desktop");
            }
            let server = window(home, Some(sha));
            let out = run(home, &publish);
            assert!(out.status.success(), "{out:?}");
            server.join().expect("server");
            let read = run(home, READ);
            assert!(read.status.success(), "{read:?}");
            assert_eq!(read.stdout, out.stdout);
            assert_eq!(
                read.stdout,
                format!("{}\n", receipt(1, generation, sha)).as_bytes()
            );
        }
    }

    #[test]
    fn invalid_receipt_never_restarts_the_counter() {
        let dir = home();
        let home = dir.path();
        let path = home.join("data/docket/install-receipt.json");
        for bad in [
            "{".to_owned(),
            receipt(2, 1, OLD),
            receipt(1, 0, OLD),
            receipt(1, 1, "abc"),
        ] {
            fixture(&path, &bad);
            assert!(!run(home, READ).status.success());
            if let Some(sha) = SOURCE_SHA {
                let server = window(home, Some(sha));
                assert!(
                    !run(home, &["install-receipt", "publish", sha])
                        .status
                        .success()
                );
                server.join().expect("server");
                assert_eq!(fs::read_to_string(&path).expect("unchanged"), bad);
            }
        }
    }
}
