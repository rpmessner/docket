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

    /// A Herdr with `WORKING` builds whose every scan call takes 0.3 s and
    /// whose listing leaves a line in `scans` as it starts.
    fn slow_herdr(home: &Path) {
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
            "#!/bin/sh\ncase \"$1\" in\nls) echo scan >> \"$HOME/scans\"; sleep 0.3; echo '{{\"terminals\":[{}]}}' ;;\nget) sleep 0.3; case \"$2\" in\n{}\n*) exit 1 ;;\nesac ;;\n*) exit 1 ;;\nesac\n",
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
        std::fs::create_dir_all(home.join("docket")).unwrap();
        File::create(home.join("docket/config.toml"))
            .unwrap()
            .write_all(
                format!(
                    "repos = [{:?}, {:?}]\n[builds]\nglobal = {TOTAL}\n",
                    a.display().to_string(),
                    b.display().to_string()
                )
                .as_bytes(),
            )
            .unwrap();
        slow_herdr(&home);
        (home, a, b)
    }

    /// Wait until the first reader's Herdr scan has started.
    fn scanning(home: &Path) {
        let end = Instant::now().checked_add(Duration::from_secs(20)).unwrap();
        while !home.join("scans").exists() {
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
}
