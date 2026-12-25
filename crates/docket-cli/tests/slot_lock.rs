//! One read of the build slots holds the machine lock from before its Herdr
//! scan until its history lines are written, so two readers at once cannot
//! both give out the last slot. Part of the `verify-slots` check
//! (.agents/skills/verify-slots/SKILL.md): the search in docket-core takes
//! each read as one step, and this test is why it may.
mod executable;
mod fixtures;
mod support;

#[cfg(test)]
mod tests {
    use docket_core::{remote::AllocationSnapshot, slots::history::History};
    use serde::Deserialize;
    use std::{
        fs::File,
        io::Write,
        path::{Path, PathBuf},
        process::{Child, Command, Stdio},
        time::{Duration, Instant},
    };

    #[derive(Debug, Deserialize)]
    struct Read {
        next: Vec<String>,
        free: Option<usize>,
        running: Option<usize>,
        granted: Vec<Grant>,
        #[serde(default)]
        ungranted: Vec<serde::de::IgnoredAny>,
    }

    #[derive(Debug, Deserialize)]
    struct Grant {
        ticket: String,
        id: usize,
    }

    #[derive(Debug, Deserialize)]
    struct Line {
        event: String,
        ticket: String,
    }

    #[derive(Deserialize)]
    struct Created {
        id: String,
    }

    /// Builds already working, so one slot of `TOTAL` is free.
    const WORKING: usize = 5;
    const TOTAL: usize = 6;

    fn on(home: &Path, root: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(root)
            .envs(super::support::sandbox(home))
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", home.join("bin").display()),
            )
            .env("TZ", "UTC")
            .args(args);
        command
    }

    fn ok(home: &Path, root: &Path, args: &[&str]) -> Vec<u8> {
        let out = on(home, root, args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8(out.stderr).unwrap()
        );
        out.stdout
    }

    /// A project at `root` with one Go ticket, whose id is returned.
    fn project(home: &Path, root: &Path, prefix: &str) -> String {
        std::fs::create_dir_all(root).unwrap();
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        ok(home, root, &["init", "--prefix", prefix]);
        let made = ok(
            home,
            root,
            &[
                "new",
                "Work",
                "--body",
                super::fixtures::proposal(),
                "--json",
            ],
        );
        let id = serde_json::from_slice::<Created>(&made).unwrap().id;
        ok(home, root, &["go", &id, "--owner"]);
        id
    }

    /// Hold the first scan at a handshake; later scans do not wait.
    fn paused_herdr(home: &Path) {
        let list: Vec<String> = (0..WORKING)
            .map(|i| format!(r#"{{"address":"t{i}","state":"live"}}"#))
            .collect();
        let replies: Vec<String> = (0..WORKING)
            .map(|i| {
                format!(
                    r#"t{i}) echo '{{"address":"t{i}","state":"live","labels":{{"ticket":"other-{i}"}},"status":{{"state":"working"}}}}' ;;"#
                )
            })
            .collect();
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in\nls) if mkdir \"$HOME/scanning\" 2>/dev/null; then\n  while [ ! -e \"$HOME/scanned\" ]; do sleep 0.01; done\nfi\necho '{{\"terminals\":[{}]}}' ;;\nget) case \"$2\" in\n{}\n*) exit 1 ;;\nesac ;;\n*) exit 1 ;;\nesac\n",
            list.join(","),
            replies.join("\n")
        );
        std::fs::create_dir_all(home.join("bin")).unwrap();
        crate::executable::install(&home.join("bin/hc"), &script, 0o700);
    }

    fn lines(home: &Path) -> Vec<Line> {
        let path = home.join(".local/share/docket/wait-history.jsonl");
        if !path.exists() {
            return Vec::new();
        }
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn logged(home: &Path, ticket: &str, event: &str) -> bool {
        lines(home)
            .iter()
            .any(|line| line.ticket == ticket && line.event == event)
    }

    fn granted(home: &Path) -> Vec<String> {
        lines(home)
            .into_iter()
            .filter(|line| line.event == "granted")
            .map(|line| line.ticket)
            .collect()
    }

    fn capacity(home: &Path, root: &Path) -> Child {
        on(home, root, &["capacity", "--json"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    }

    fn finish(reader: Child) -> Read {
        let out = reader.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// The window's slot read, which never waits for the lock.
    fn window(home: &Path) -> AllocationSnapshot {
        let mut child = on(home, home, &["remote", "snapshot", "--json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(br#"{"v":1,"read":"allocation"}"#)
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn machine(dir: &tempfile::TempDir) -> (PathBuf, PathBuf, PathBuf) {
        let home = dir.path().canonicalize().unwrap();
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        configure(&home, &a, &b, TOTAL);
        paused_herdr(&home);
        (home, a, b)
    }

    fn configure(home: &Path, a: &Path, b: &Path, total: usize) {
        std::fs::create_dir_all(home.join("docket")).unwrap();
        File::create(home.join("docket/config.toml"))
            .unwrap()
            .write_all(
                format!(
                    "repos = [{:?}, {:?}]\n[builds]\nglobal = {total}\n",
                    a.display().to_string(),
                    b.display().to_string()
                )
                .as_bytes(),
            )
            .unwrap();
    }

    /// Wait until the first reader's Herdr scan has started.
    fn scanning(home: &Path) {
        let end = Instant::now().checked_add(Duration::from_secs(20)).unwrap();
        while !home.join("scanning").exists() {
            assert!(Instant::now() < end, "no Herdr scan started in 20 s");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// While `docket capacity` scans Herdr it already holds the machine lock
    /// and has written no grant: the scan, the history read and the write are
    /// one hold.
    #[test]
    fn the_herdr_scan_and_the_grant_sit_inside_one_lock_hold() {
        let dir = tempfile::tempdir().unwrap();
        let (home, a, _) = machine(&dir);
        let first = capacity(&home, &a);
        scanning(&home);
        let lock = History::new(&home.join(".local/share/docket")).lock(Duration::ZERO);
        let written = granted(&home);
        File::create(home.join("scanned")).unwrap();
        assert!(
            lock.is_err(),
            "the machine lock was free while a read scanned Herdr"
        );
        drop(lock);
        assert!(
            written.is_empty(),
            "a grant was written mid-scan: {written:?}"
        );
        assert_eq!(finish(first).next.len(), 1);
        assert_eq!(granted(&home).len(), 1);
    }

    /// With one slot free, a second `docket capacity` and the window's read
    /// both arrive while the first read holds the lock. The window does not
    /// wait: it ranks nothing and writes nothing. The second reader waits,
    /// then sees the first one's grant and no free slot.
    #[test]
    fn readers_arriving_mid_read_cannot_give_the_slot_out_again() {
        let dir = tempfile::tempdir().unwrap();
        let (home, a, b) = machine(&dir);
        let first = capacity(&home, &a);
        scanning(&home);
        let second = capacity(&home, &b);
        let seen = window(&home);
        File::create(home.join("scanned")).unwrap();
        assert_eq!(
            seen.allocation.and_then(|allocation| allocation.usage),
            None,
            "the window ranked slots while another read held the lock"
        );
        let (first, second) = (finish(first), finish(second));
        assert_eq!(first.next.len(), 1, "{first:?}");
        assert!(second.next.is_empty(), "{second:?}");
        assert_eq!(second.free, Some(0), "{second:?}");
        assert_eq!(granted(&home), first.next);
    }

    fn startup_terminal(home: &Path, ticket: &str, grant: usize) {
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in\nls) if [ -f \"$HOME/turn\" ]; then echo '{{\"terminals\":[{{\"address\":\"t0\",\"state\":\"live\"}}]}}'; else echo '{{\"terminals\":[]}}'; fi ;;\nget) printf '{{\"address\":\"t0\",\"state\":\"live\",\"labels\":{{\"ticket\":\"{ticket}\",\"docket.launch\":\"{grant}\"}},\"created_ms\":42,\"turn\":0%s}}\\n' \"$(/usr/bin/cat \"$HOME/turn\")\" ;;\n*) exit 1 ;;\nesac\n"
        );
        std::fs::create_dir_all(home.join("bin")).unwrap();
        crate::executable::install(&home.join("bin/hc"), &script, 0o700);
    }

    fn turn(home: &Path, suffix: &str) {
        File::create(home.join("turn"))
            .unwrap()
            .write_all(suffix.as_bytes())
            .unwrap();
    }

    fn redeemed_machine(dir: &tempfile::TempDir) -> (PathBuf, PathBuf, PathBuf, String, String) {
        let home = dir.path().canonicalize().unwrap();
        let (a, b) = (home.join("a"), home.join("b"));
        let apple = project(&home, &a, "apple");
        let pear = project(&home, &b, "pear");
        configure(&home, &a, &b, 1);
        startup_terminal(&home, &apple, 0);
        let first = finish(capacity(&home, &a));
        assert_eq!(first.next, [apple.as_str()]);
        let id = first.granted[0].id;
        startup_terminal(&home, &apple, id);
        ok(
            &home,
            &a,
            &["slot", "redeem", &apple, "new", &id.to_string()],
        );
        (home, a, b, apple, pear)
    }

    #[test]
    fn startup_idle_keeps_the_redeemed_slot() {
        let dir = tempfile::tempdir().unwrap();
        let (home, a, b, apple, _) = redeemed_machine(&dir);
        turn(&home, "");
        let bare = finish(capacity(&home, &b));
        assert_eq!(bare.running, Some(1));
        assert_eq!(bare.free, Some(0), "{bare:?}");
        assert!(bare.granted.is_empty(), "{bare:?}");
        assert!(bare.ungranted.is_empty(), "{bare:?}");
        assert!(logged(&home, &apple, "started"));

        turn(&home, r#", "status":{"state":"idle"}"#);
        let idle = finish(capacity(&home, &b));
        assert_eq!(idle.running, Some(0));
        assert_eq!(idle.free, Some(0), "{idle:?}");
        assert!(idle.granted.is_empty(), "{idle:?}");
        assert!(!logged(&home, &apple, "freed"));

        turn(&home, r#", "status":{"state":"working"}"#);
        let apple_reader = capacity(&home, &a);
        let pear_reader = capacity(&home, &b);
        let (apple_read, pear_read) = (finish(apple_reader), finish(pear_reader));
        for read in [&apple_read, &pear_read] {
            assert_eq!(read.running, Some(1), "{read:?}");
            assert_eq!(read.free, Some(0), "{read:?}");
            assert!(read.ungranted.is_empty(), "{read:?}");
            assert!(read.granted.is_empty(), "{read:?}");
        }
    }

    #[test]
    fn idle_after_working_frees_the_slot() {
        let dir = tempfile::tempdir().unwrap();
        let (home, _, b, apple, pear) = redeemed_machine(&dir);
        turn(&home, r#", "status":{"state":"working"}"#);
        let working = finish(capacity(&home, &b));
        assert_eq!(working.running, Some(1), "{working:?}");
        assert!(working.granted.is_empty(), "{working:?}");
        assert!(working.ungranted.is_empty(), "{working:?}");

        turn(&home, r#", "status":{"state":"idle"}"#);
        let idle = finish(capacity(&home, &b));
        assert_eq!(idle.running, Some(0), "{idle:?}");
        assert_eq!(idle.next, [pear.as_str()]);
        assert_eq!(idle.granted.len(), 1, "{idle:?}");
        assert_eq!(idle.granted[0].ticket, pear);
        assert!(logged(&home, &apple, "freed"));
    }
}
