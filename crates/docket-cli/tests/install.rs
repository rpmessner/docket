mod support;

#[cfg(test)]
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod tests {
    use docket_core::consumer_contract::{Contract, JSON};
    use std::{
        fs,
        io::Write,
        os::unix::fs::{PermissionsExt, symlink},
        path::{Path, PathBuf},
        process::{Command, Output},
    };

    fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
        fs::File::create(path)
            .unwrap()
            .write_all(bytes.as_ref())
            .unwrap();
    }

    struct Fixture {
        _scratch: tempfile::TempDir,
        root: PathBuf,
        version: u64,
    }

    impl Fixture {
        fn new() -> Self {
            let scratch = tempfile::tempdir().unwrap();
            let root = scratch.path().canonicalize().unwrap();
            fs::create_dir_all(root.join("crates/docket-core/src")).unwrap();
            write(
                root.join("crates/docket-core/src/consumer_contract.json"),
                JSON,
            );
            fs::create_dir_all(root.join(".config/docket/consumer-contract")).unwrap();
            fs::create_dir_all(root.join(".cargo/bin")).unwrap();
            fs::create_dir(root.join("tools")).unwrap();
            let version = serde_json::from_str::<Contract>(JSON).unwrap().version;
            let fixture = Self {
                _scratch: scratch,
                root,
                version,
            };
            fixture.declare(&format!("{{\"version\":{version}}}"));
            fixture.git(&["init", "-q"]);
            fixture.commit(&["crates"]);
            fixture
        }

        fn git(&self, args: &[&str]) -> String {
            let output = Command::new("git")
                .current_dir(&self.root)
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap().trim().into()
        }

        fn commit(&self, paths: &[&str]) {
            let mut args = vec!["add", "--"];
            args.extend(paths);
            self.git(&args);
            self.git(&[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.test",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "fixture",
            ]);
        }

        fn receipt(&self) -> Option<docket_wire::InstalledRevision> {
            docket_wire::read_install_receipt(
                &self.root.join(".local/share/docket/install-receipt.json"),
            )
        }

        fn declare(&self, json: &str) {
            write(
                self.root
                    .join(".config/docket/consumer-contract/guard-hook.json"),
                json,
            );
        }

        fn stub_cargo(&self, script: &str) {
            let cargo = self.root.join("tools/cargo");
            write(&cargo, format!("#!/bin/sh\nset -eu\n{script}\n"));
            fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn install(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&self.root)
                .envs(super::support::sandbox(&self.root))
                // Keep declaration lookup fixed to HOME while allowing a relocated timer.
                .env("XDG_CONFIG_HOME", self.root.join("config"))
                .env(
                    "PATH",
                    format!("{}:/usr/bin:/bin", self.root.join("tools").display()),
                )
                .env("CANDIDATE", env!("CARGO_BIN_EXE_docket"))
                .arg("install")
                .args(args)
                .output()
                .unwrap()
        }

        fn updater(&self) -> PathBuf {
            let updater = self.root.join(".local/share/docket/updater");
            fs::create_dir_all(&updater).unwrap();
            fs::set_permissions(&updater, fs::Permissions::from_mode(0o700)).unwrap();
            write(updater.join("enrollment.json"), "old consent");
            write(updater.join("schedule-status.json"), "old status");
            updater
        }

        fn cli(&self) -> PathBuf {
            self.root.join(".cargo/bin/docket")
        }

        fn link_cli(&self, updater: &Path) -> PathBuf {
            let name = "build-11111111111111111111111111111111";
            fs::create_dir_all(updater.join(name).join("bin")).unwrap();
            let previous = updater.join(name).join("bin/docket");
            write(&previous, "previous docket");
            symlink(name, updater.join("current")).unwrap();
            symlink(updater.join("current/bin/docket"), self.cli()).unwrap();
            previous
        }

        fn bind_cli(&self, updater: &Path) {
            let path = serde_json::to_string(&self.cli()).unwrap();
            let target = serde_json::to_string(&updater.join("current/bin/docket")).unwrap();
            write(
                updater.join("install.json"),
                format!(
                    r#"{{"version":1,
                "builds":{{"build-11111111111111111111111111111111":[]}},
                "bindings":{{"links":{{{path}:{target}}}}}}}"#
                ),
            );
        }
    }

    #[test]
    fn invalid_guard_declarations_do_not_kick_off_an_install() {
        let f = Fixture::new();
        write(f.cli(), "old docket");
        let updater = f.updater();
        f.stub_cargo("touch cargo-ran");
        let version = f.version;
        for invalid in [
            "[1]".into(),
            "{\"version\":true}".into(),
            format!("{{\"version\":{version},\"version\":{version}}}"),
            "{\"version\":0}".into(),
            format!("{{\"version\":{version},\"issue_chat\":true}}"),
            format!("{{\"version\":{version}}}{:256}", ""),
        ] {
            f.declare(&invalid);
            let out = f.install(&[]);
            assert!(!out.status.success(), "{out:?}");
            let error = String::from_utf8(out.stderr).unwrap();
            assert!(error.contains("guard hook declares no version"), "{error}");
            assert!(error.contains("JSON refusal codes"), "{error}");
            assert_eq!(fs::read_to_string(f.cli()).unwrap(), "old docket");
            assert!(updater.join("enrollment.json").is_file());
            assert!(!f.root.join("cargo-ran").exists());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_named_override_warns_and_passes_the_cli_only_flag_to_locked_cargo() {
        let f = Fixture::new();
        f.declare("{\"version\":3}");
        f.stub_cargo("printf '%s\\n' \"$@\" > cargo-args");
        let wrong = f.install(&["--accept-behind", "launcher"]);
        assert!(!wrong.status.success(), "{wrong:?}");
        let error = String::from_utf8(wrong.stderr).unwrap();
        assert!(
            error.contains("unknown consumer: launcher; choose guard-hook"),
            "{error}"
        );
        assert!(!f.root.join("cargo-args").exists());
        let out = f.install(&["--accept-behind", "guard-hook", "--no-default-features"]);
        assert!(out.status.success(), "{out:?}");
        let warning = String::from_utf8(out.stderr).unwrap();
        assert!(
            warning.contains("WARNING: --accept-behind guard-hook: guard hook declares version 3"),
            "{warning}"
        );
        assert_eq!(
            fs::read_to_string(f.root.join("cargo-args")).unwrap(),
            "install\n--path\ncrates/docket-cli\n--locked\n--no-default-features\n"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn successful_window_install_records_the_revision_for_relaunch() {
        let f = Fixture::new();
        let first = f.git(&["rev-parse", "HEAD"]);
        f.stub_cargo("test \"$DOCKET_SOURCE_SHA\" = \"$(git rev-parse HEAD)\"");
        let out = f.install(&[]);
        assert!(out.status.success(), "{out:?}");
        let original = f.receipt().unwrap();
        assert_eq!(original.source_sha, first);
        assert_eq!(original.generation, 1);

        write(f.root.join("crates/change"), "new revision");
        f.commit(&["crates"]);
        f.stub_cargo("exit 3");
        assert_eq!(f.install(&[]).status.code(), Some(3));
        assert_eq!(f.receipt().unwrap(), original);

        f.stub_cargo("test \"$DOCKET_SOURCE_SHA\" = \"$(git rev-parse HEAD)\"");
        let out = f.install(&["--no-default-features"]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(f.receipt().unwrap(), original);
        let out = f.install(&[]);
        assert!(out.status.success(), "{out:?}");
        let updated = f.receipt().unwrap();
        assert_eq!(updated.source_sha, f.git(&["rev-parse", "HEAD"]));
        assert_ne!(updated.source_sha, first);
        assert_eq!(updated.generation, 2);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_revision_does_not_fail_a_successful_install() {
        let f = Fixture::new();
        let data = f.root.join(".local/share/docket");
        fs::create_dir_all(&data).unwrap();
        let receipt = data.join("install-receipt.json");
        write(&receipt, "corrupt");
        f.stub_cargo("exit 0");
        let out = f.install(&[]);
        assert!(out.status.success(), "{out:?}");
        let stderr = std::str::from_utf8(&out.stderr).unwrap();
        assert!(stderr.contains("could not record its revision"));
        assert_eq!(fs::read_to_string(receipt).unwrap(), "corrupt");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn legacy_install_retires_only_managed_schedules_and_requires_the_recorded_link() {
        let f = Fixture::new();
        let updater = f.updater();
        let previous = f.link_cli(&updater);
        let systemd = f.root.join("config/systemd/user");
        fs::create_dir_all(&systemd).unwrap();
        let timer = systemd.join("docket-updater.timer");
        let user_service = systemd.join("docket-updater-login.service");
        write(&timer, "# managed by docket updater schedule\n[Timer]\n");
        write(&user_service, "[Unit]\nDescription=Not Docket managed\n");
        f.stub_cargo(
            r#"test "$5" = --root && test "$6" = "$HOME/.cargo" && test "$7" = --force
printf 'new docket' > "$6/bin/docket.new"
mv "$6/bin/docket.new" "$6/bin/docket""#,
        );
        let refused = f.install(&[]);
        assert!(!refused.status.success(), "{refused:?}");
        assert!(
            String::from_utf8(refused.stderr)
                .unwrap()
                .contains("Refusing to replace linked")
        );
        assert!(f.cli().is_symlink());
        assert!(!timer.exists());
        assert!(user_service.exists());
        assert!(!updater.join("enrollment.json").exists());
        assert!(!updater.join("schedule-status.json").exists());
        f.bind_cli(&updater);
        let out = f.install(&[]);
        assert!(out.status.success(), "{out:?}");
        assert!(!f.cli().is_symlink());
        assert_eq!(fs::read_to_string(f.cli()).unwrap(), "new docket");
        assert_eq!(fs::read_to_string(previous).unwrap(), "previous docket");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn managed_timer_with_crlf_is_retired_despite_an_undecodable_unrelated_unit() {
        let f = Fixture::new();
        let systemd = f.root.join("config/systemd/user");
        fs::create_dir_all(&systemd).unwrap();
        let timer = systemd.join("docket-updater.timer");
        let unrelated = systemd.join("docket-updater-login.service");
        write(
            &timer,
            "# managed by docket updater schedule\r\n[Timer]\r\n",
        );
        write(&unrelated, [0xff]);
        f.stub_cargo("exit 0");
        let out = f.install(&[]);
        assert!(out.status.success(), "{out:?}");
        assert!(!timer.exists(), "managed timer was not retired: {out:?}");
        assert_eq!(fs::read(unrelated).unwrap(), [0xff]);
        assert!(out.stderr.is_empty(), "{out:?}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_install_signs_the_same_binary_and_restores_it_after_a_failed_reinstall() {
        let f = Fixture::new();
        let updater = f.updater();
        let previous = f.link_cli(&updater);
        f.bind_cli(&updater);
        fs::create_dir_all(f.root.join("scripts/mac")).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/mac/Docket.icns"),
            f.root.join("scripts/mac/Docket.icns"),
        )
        .unwrap();
        f.commit(&["scripts"]);
        let agents = f.root.join("Library/LaunchAgents");
        fs::create_dir_all(&agents).unwrap();
        let agent = agents.join("org.docketapp.docket-updater.plist");
        write(
            &agent,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>org.docketapp.docket-updater</string>
</dict></plist>"#,
        );
        f.stub_cargo(
            r#"test "$DOCKET_SOURCE_SHA" = "$(git rev-parse HEAD)"
test "$5" = --root && test "$6" = "$HOME/.cargo" && test "$7" = --force
cp "$CANDIDATE" "$6/bin/docket.new"
mv "$6/bin/docket.new" "$6/bin/docket""#,
        );
        let app = f.root.join("Applications/Docket.app");
        for _ in 0..2 {
            let out = f.install(&[]);
            assert!(out.status.success(), "{out:?}");
            for path in [f.cli(), app.join("Contents/MacOS/Docket")] {
                let version = Command::new(path).arg("--version").output().unwrap();
                assert!(version.status.success(), "{version:?}");
                assert_eq!(
                    String::from_utf8(version.stdout).unwrap().trim(),
                    concat!("docket ", env!("CARGO_PKG_VERSION"))
                );
            }
        }
        assert!(!updater.join("enrollment.json").exists());
        assert!(!agent.exists());
        let receipt = f.receipt().unwrap();
        assert_eq!(receipt.source_sha, f.git(&["rev-parse", "HEAD"]));
        assert_eq!(receipt.generation, 1);
        let before = fs::read(f.cli()).unwrap();
        f.stub_cargo(
            r#"printf '#!/bin/sh\nexit 1\n' > "$6/bin/docket.new"
chmod +x "$6/bin/docket.new"
mv "$6/bin/docket.new" "$6/bin/docket""#,
        );
        let refused = f.install(&[]);
        assert!(!refused.status.success(), "{refused:?}");
        assert_eq!(fs::read(f.cli()).unwrap(), before);
        assert_eq!(f.receipt().unwrap(), receipt);
        assert_eq!(fs::read_to_string(previous).unwrap(), "previous docket");
    }
}
