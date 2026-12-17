#[cfg(unix)]
#[cfg(test)]
mod tests {

    use docket_core::herdr::{isolate_mac_client, window_snapshot};
    use std::{
        fs,
        io::Write,
        process::Command,
        time::{Duration, Instant},
    };

    // The pinned client is process-wide, so exercise successive refreshes in one test.
    #[test]
    fn slow_mac_snapshot_probes_once_and_rechecks_on_refresh() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        let hc = root.join("hc");
        let calls = root.join("calls");
        let mut listing = fs::File::create(root.join("listing")).unwrap();
        let terminals: Vec<_> = (1..=12)
            .map(|n| format!(r#"{{"address":"t{n}","state":"live"}}"#))
            .collect();
        writeln!(listing, "{{\"terminals\":[{}]}}", terminals.join(",")).unwrap();
        let script = r#"#!/bin/sh
export HOME="${0%/*}"
cd "$HOME" || exit 1
echo "$*" >> calls
if test -f stopped; then exit 1; fi
if test -f hung; then exec /bin/sleep 5; fi
if test -f retry; then
  case "$1:$2" in
    server:status) echo '{"pid":123}' ;;
    ls:--json) if test ! -f delayed; then : > delayed; exec /bin/sleep 5; fi; echo '{"terminals":[]}' ;;
    *) exit 1 ;;
  esac
  exit 0
fi
/bin/sleep 0.24 || exit 1
case "$1:$2" in
 server:status) echo '{"pid":123}' ;;
 ls:--all) echo '{"terminals":[]}' ;;
 ls:--json) read -r row < listing; echo "$row" ;;
 get:t12) echo '{"address":"t12","state":"live","name":"desk","labels":{"role":"coordinator"}}' ;;
 get:*) echo '{"state":"live","labels":{}}' ;;
 *) exit 1 ;;
esac
"#;
        assert!(
            Command::new("/bin/sh")
                .args([
                    "-c",
                    "printf '%s' \"$1\" > \"$2\" && chmod 700 \"$2\"",
                    "fixture",
                    script
                ])
                .arg(&hc)
                .status()
                .unwrap()
                .success()
        );
        isolate_mac_client(&hc).unwrap();
        let live = window_snapshot().unwrap();
        assert_eq!(live.terminal_name("t12"), Some("desk"));
        let log = fs::read_to_string(&calls).unwrap();
        assert_eq!(log.matches("server status --json").count(), 1, "{log}");
        assert_eq!(log.matches("ls --all").count(), 2);

        fs::File::create(&calls).unwrap();
        let stopped = root.join("stopped");
        fs::File::create(&stopped).unwrap();
        assert!(window_snapshot().is_err());
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "server status --json\n"
        );
        fs::remove_file(stopped).unwrap();
        fs::File::create(root.join("hung")).unwrap();
        let start = Instant::now();
        assert_eq!(
            window_snapshot().unwrap_err().kind(),
            std::io::ErrorKind::TimedOut
        );
        assert!(start.elapsed() < Duration::from_secs(2));
        fs::remove_file(root.join("hung")).unwrap();
        fs::File::create(&calls).unwrap();
        fs::File::create(root.join("retry")).unwrap();
        docket_core::herdr::snapshot().unwrap();
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "server status --json\nls --json\nls --json\n"
        );
    }
}
