#[cfg(test)]
#[cfg(unix)]
#[path = "../../test-support/executable.rs"]
mod executable;

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use docket_core::herdr::{
        self, coordinator_snapshot, snapshot, stopped_addresses, window_snapshot,
    };
    use std::{
        env, fs,
        io::Write,
        path::{Path, PathBuf},
        process::Command,
        time::{Duration, Instant},
    };

    const SCRIPT: &str = r#"export HOME="${0%/*}"
cd "$HOME" || exit 1
echo "$*" >> calls
read -r mode delay < scenario || exit 1
case "$mode" in
 retry) if test "$1:$2" = ls:--json && test ! -f delayed; then : > delayed; exec /bin/sleep 5; fi ;;
 incomplete) if test "$2" = t50; then echo '{"state":"live"}'; exit 0; fi ;;
 broken-history) if test "$2" = --all; then exit 1; fi ;;
esac
/bin/sleep "$delay" || exit 1
case "$1:$2" in
 machine:ls) echo '{"machines":[]}' ;;
 machine:add) exit 0 ;;
 ls:--all) echo '{"terminals":[{"address":"t99","state":"finished"}]}' ;;
 ls:--json) read -r row < listing; echo "$row" ;;
 get:t99) echo '{"address":"t99","state":"finished"}' ;;
 get:t12) echo '{"address":"t12","state":"live","name":"desk","labels":{"role":"coordinator"},"foreground":{"name":"pi"},"status":{"app":"pi","state":"working"}}' ;;
 get:*) printf '{"address":"%s","state":"live","labels":{"ticket":"app-%s"}}' "$2" "${2#t}" ;;
 send:--json) echo '{}' ;;
 *) exit 1 ;;
esac
"#;

    fn scenario(root: &Path, mode: &str, count: usize) {
        fs::File::create(root.join("calls")).unwrap();
        writeln!(fs::File::create(root.join("scenario")).unwrap(), "{mode}").unwrap();
        let terminals: Vec<_> = (1..=count)
            .map(|n| format!(r#"{{"address":"t{n}","state":"live"}}"#))
            .collect();
        writeln!(
            fs::File::create(root.join("listing")).unwrap(),
            "{{\"terminals\":[{}]}}",
            terminals.join(",")
        )
        .unwrap();
    }

    fn busy_snapshots(root: &Path) {
        for count in [25, 50] {
            for (name, read) in ["live", "window", "strict"].into_iter().zip([
                snapshot,
                window_snapshot,
                coordinator_snapshot,
            ]) {
                scenario(root, "busy 0.01", count);
                let start = Instant::now();
                let live = read().unwrap();
                let elapsed = start.elapsed();
                assert!(
                    elapsed < Duration::from_secs(3),
                    "{name} {count} terminals: {elapsed:?}"
                );
                assert_eq!(live.terminal_name("t12"), Some("desk"));
                assert_eq!(live.builds.len(), count.checked_sub(1).unwrap());
                assert!(
                    live.ticket_terminals()
                        .contains_key(&format!("app-{count}"))
                );
            }
        }
    }

    fn incomplete_snapshots(root: &Path) {
        // A coordinator and many labels were already seen when the last get lost its labels.
        scenario(root, "incomplete 0", 50);
        for read in [snapshot, window_snapshot, coordinator_snapshot] {
            assert_eq!(read().unwrap_err().kind(), std::io::ErrorKind::InvalidData);
        }
        scenario(root, "broken-history 0", 12);
        assert!(coordinator_snapshot().is_err());
        assert!(stopped_addresses().is_err());
        assert_eq!(
            window_snapshot().unwrap().terminal_name("t12"),
            Some("desk")
        );
    }

    const FIXTURE: &str = "DOCKET_SNAPSHOT_FIXTURE";

    fn run_in_sandbox() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        let child = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::snapshots_keep_separate_budgets_for_listing_and_history",
            ])
            .env(FIXTURE, root)
            .env("HOME", root)
            .env("PATH", root)
            .env("DOCKET_HERDR_FIXTURE_ROOT", root)
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{}",
            String::from_utf8(child.stdout).unwrap()
        );
    }

    #[derive(Debug, serde::Deserialize)]
    struct Machines {
        machines: Vec<serde::de::IgnoredAny>,
    }

    #[test]
    fn snapshots_keep_separate_budgets_for_listing_and_history() {
        let Some(root) = env::var_os(FIXTURE).map(PathBuf::from) else {
            run_in_sandbox();
            return;
        };
        let root = root.as_path();
        let hc = root.join("hc");
        let calls = root.join("calls");
        super::executable::install_hc(&hc, SCRIPT, 0o700);
        busy_snapshots(root);
        incomplete_snapshots(root);

        scenario(root, "slow 0.24", 12);
        let live = window_snapshot().unwrap();
        assert_eq!(live.terminal_name("t12"), Some("desk"));
        let log = fs::read_to_string(&calls).unwrap();
        assert_eq!(log.matches("ls --all").count(), 2);

        let machines = || {
            let deadline = Instant::now().checked_add(Duration::from_secs(2)).unwrap();
            herdr::query::<Machines>(&["machine", "ls", "--json"], deadline)
        };
        assert_eq!(machines().unwrap().machines.len(), 0);

        scenario(root, "retry 0", 0);
        snapshot().unwrap();
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "ls --json\nls --json\n"
        );

        scenario(root, "slow 0.24", 0);
        assert!(stopped_addresses().unwrap().contains("t99"));
        assert_eq!(fs::read_to_string(&calls).unwrap(), "ls --all --json\n");

        scenario(root, "slow 0.30", 0);
        docket_core::question::delivery::Wake::Closed("alpha".into(), 7)
            .send("t12".into())
            .unwrap();

        scenario(root, "slow 0", 0);
        docket_core::question::delivery::Wake::Closed("alpha".into(), 7)
            .attempt(&docket_core::coordinator::Route::Label {
                address: "t12".into(),
            })
            .unwrap();
        let log = fs::read_to_string(&calls).unwrap();
        assert!(
            log.contains("send --json --if working t12 [docket] alpha #7 closed without merge\n"),
            "{log}"
        );

        scenario(root, "slow 0", 0);
        docket_core::question::delivery::Wake::Closed("alpha".into(), 7)
            .attempt(&docket_core::coordinator::Route::Covered {
                global_address: "t12".into(),
                warning: None,
            })
            .unwrap();
        let log = fs::read_to_string(&calls).unwrap();
        assert!(
            log.contains(
                "send --json --if working t12 [docket] alpha #7 closed without merge This repo has no coordinator.\n"
            ),
            "{log}"
        );

        scenario(root, "busy 0", 0);
        herdr::add_machine("studio", "studio.invalid").unwrap();
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "machine add --json --name studio studio.invalid\n"
        );
    }
}
