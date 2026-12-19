//! Machine slot settings as `docket capacity` reports them: total, guaranteed,
//! shared, and the grants and waits ranked on read from the wait history.
mod executable;
mod fixtures;
mod support;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{
        fs::File,
        io::Write,
        path::{Path, PathBuf},
        process::{Command, Output},
    };

    #[derive(Debug, Deserialize)]
    struct Shown {
        total: Option<u32>,
        guaranteed: usize,
        shared: Option<u32>,
    }

    #[derive(Deserialize)]
    struct Ordered {
        order: Vec<String>,
    }

    fn docket(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(args)
            .output()
            .unwrap()
    }

    fn json(root: &Path) -> Shown {
        let out = docket(root, &["capacity", "--json"]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// A docket checkout whose owner config lists `repos` (the checkout itself first).
    /// Sibling projects are plain paths: they are configured, not checked out.
    fn checkout(root: &Path, settings: &str, repos: &[&str]) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            docket(root, &["init", "--prefix", "apple"])
                .status
                .success()
        );
        let listed: Vec<String> = repos.iter().map(|repo| format!("{repo:?}")).collect();
        std::fs::create_dir_all(root.join("docket")).unwrap();
        File::create(root.join("docket/config.toml"))
            .unwrap()
            .write_all(format!("repos = [{}]\n{settings}", listed.join(", ")).as_bytes())
            .unwrap();
    }

    fn root_path(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().canonicalize().unwrap()
    }

    const SIBLINGS: [&str; 2] = ["/nope/b", "/nope/c"];

    #[test]
    fn text_and_json_show_total_guaranteed_and_shared() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(
            &root,
            "[builds]\nglobal = 8\n",
            &[&me, SIBLINGS[0], SIBLINGS[1]],
        );
        let value = json(&root);
        assert_eq!(
            (value.total, value.guaranteed, value.shared),
            (Some(8), 3, Some(5))
        );
    }

    #[test]
    fn parking_a_project_moves_its_guaranteed_slot_into_shared() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        let settings = format!("parked = [{:?}]\n[builds]\nglobal = 8\n", SIBLINGS[1]);
        checkout(&root, &settings, &[&me, SIBLINGS[0], SIBLINGS[1]]);
        let value = json(&root);
        assert_eq!((value.guaranteed, value.shared), (2, Some(6)));
    }

    #[test]
    fn more_unparked_projects_than_total_say_they_share_the_total() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        let repos = [&me, "/nope/b", "/nope/c", "/nope/d"];
        checkout(&root, "[builds]\nglobal = 3\n", &repos);
        let value = json(&root);
        assert_eq!((value.guaranteed, value.shared), (4, Some(0)));
    }

    #[test]
    fn unset_total_keeps_the_no_limit_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "", &[&me, SIBLINGS[0]]);
        let value = json(&root);
        assert!(value.total.is_none() && value.shared.is_none(), "{value:?}");
        assert_eq!(value.guaranteed, 2);
    }

    #[test]
    fn malformed_order_refuses_capacity_rather_than_ignoring_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "[builds]\nglobal = 8\norder = \"docket\"\n", &[&me]);
        let out = docket(&root, &["capacity"]);
        assert!(!out.status.success());
    }

    #[test]
    fn order_is_owner_only_and_limited_to_configured_projects() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(&root, "[builds]\nglobal = 8\n", &[&me, SIBLINGS[0]]);
        let no_owner = docket(&root, &["capacity", "order", &me]);
        assert!(!no_owner.status.success());
        let stranger = docket(&root, &["capacity", "order", "/nope/zzz", "--owner"]);
        assert!(!stranger.status.success());
        let repeated = docket(&root, &["capacity", "order", &me, &me, "--owner"]);
        assert!(!repeated.status.success());
        assert_eq!(
            std::fs::read_to_string(root.join("docket/config.toml")).unwrap(),
            format!(
                "repos = [{me:?}, {:?}]\n[builds]\nglobal = 8\n",
                SIBLINGS[0]
            )
        );
    }

    #[test]
    fn owner_order_write_keeps_unrelated_settings_and_comments() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        checkout(
            &root,
            "# keep me\nnotifications = false\n[builds]\nglobal = 8 # the total\n",
            &[&me, SIBLINGS[0]],
        );
        let out = docket(
            &root,
            &["capacity", "order", SIBLINGS[0], "--owner", "--json"],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        let ordered: Ordered = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(ordered.order, [SIBLINGS[0]]);
        let saved = std::fs::read_to_string(root.join("docket/config.toml")).unwrap();
        assert!(saved.contains("# keep me"), "{saved}");
        assert!(saved.contains("notifications = false"), "{saved}");
        assert!(saved.contains("global = 8 # the total"), "{saved}");
        let shown = json(&root);
        assert_eq!(shown.total, Some(8));
    }

    // Ranking on read: a fake Herdr on PATH and the machine's wait history in
    // the sandbox's data folder (docs/specs/build-slots.md, decision 21).

    #[derive(Debug, Deserialize)]
    struct Read {
        running: Option<usize>,
        next: Vec<String>,
        granted: Vec<Granted>,
        waiting: Vec<Waiting>,
        status: String,
        remaining: Option<usize>,
        slots_paused: Option<String>,
    }

    #[derive(Debug, Deserialize)]
    struct Granted {
        ticket: String,
        job: String,
        slot: String,
        at: String,
        expires: String,
    }

    #[derive(Debug, Deserialize)]
    struct Waiting {
        ticket: String,
        place: usize,
        ahead: Vec<Ahead>,
    }

    #[derive(Debug, Deserialize)]
    struct Ahead {
        ticket: String,
    }

    #[derive(Debug, Deserialize)]
    struct Line {
        event: String,
        ticket: String,
        go_at: Option<String>,
    }

    #[derive(Deserialize)]
    struct Created {
        id: String,
        created: String,
    }

    /// `docket` in `root`, with `home` as the machine (config, data, fake `hc`).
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

    fn read(home: &Path, root: &Path) -> Read {
        serde_json::from_slice(&ok(home, root, &["capacity", "--json"])).unwrap()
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

    /// A project checkout at `root` with ticket prefix `prefix`.
    fn project(home: &Path, root: &Path, prefix: &str) {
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
    }

    fn create(home: &Path, root: &Path, extra: &[&str]) -> Created {
        let mut args = vec![
            "new",
            "Work",
            "--body",
            super::fixtures::proposal(),
            "--json",
        ];
        args.extend(extra);
        serde_json::from_slice(&ok(home, root, &args)).unwrap()
    }

    /// A new Go ticket in `root`.
    fn go(home: &Path, root: &Path, extra: &[&str]) -> String {
        let id = create(home, root, extra).id;
        ok(home, root, &["go", &id, "--owner"]);
        id
    }

    fn configure(home: &Path, roots: &[&Path], settings: &str) {
        let listed: Vec<String> = roots
            .iter()
            .map(|root| format!("{:?}", root.display().to_string()))
            .collect();
        std::fs::create_dir_all(home.join("docket")).unwrap();
        File::create(home.join("docket/config.toml"))
            .unwrap()
            .write_all(format!("repos = [{}]\n{settings}", listed.join(", ")).as_bytes())
            .unwrap();
    }

    /// A fake Herdr whose terminals carry `ticket` labels with turn `state`s.
    fn herdr(home: &Path, terminals: &[(&str, &str)]) {
        let list: Vec<String> = (0..terminals.len())
            .map(|i| format!(r#"{{"address":"t{i}","state":"live"}}"#))
            .collect();
        let replies: Vec<String> = terminals
            .iter()
            .enumerate()
            .map(|(i, (ticket, state))| {
                format!(
                    r#"t{i}) echo '{{"address":"t{i}","state":"live","labels":{{"ticket":"{ticket}"}},"status":{{"state":"{state}"}}}}' ;;"#
                )
            })
            .collect();
        let script = format!(
            "#!/bin/sh\n[ -f \"$HOME/slow\" ] && sleep 0.3\ncase \"$1\" in\nls) echo '{{\"terminals\":[{}]}}' ;;\nget) case \"$2\" in\n{}\n*) exit 1 ;;\nesac ;;\n*) exit 1 ;;\nesac\n",
            list.join(","),
            replies.join("\n")
        );
        std::fs::create_dir_all(home.join("bin")).unwrap();
        crate::executable::install(&home.join("bin/hc"), &script, 0o700);
    }

    fn tickets(rows: &[Granted]) -> Vec<&str> {
        rows.iter().map(|row| row.ticket.as_str()).collect()
    }

    /// The 2026-12-18 jam, replayed: quota-stalled and turn-ended terminals
    /// hold no slot, and "8 of 8" appears only when 8 turns work.
    #[test]
    fn stalled_and_ended_turns_hold_no_slot() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 8\n");
        let ids: Vec<String> = (0..6).map(|_| go(&home, &home, &[])).collect();
        herdr(
            &home,
            &[
                ("other-1", "working"),
                ("other-2", "working"),
                ("other-3", "working"),
                ("other-4", "working"),
                ("other-5", "done"),
                ("other-6", "done"),
                // A usage limit leaves the agent idle at its prompt.
                ("other-7", "idle"),
                ("other-8", "idle"),
            ],
        );
        let shown = read(&home, &home);
        assert_eq!(shown.running, Some(4));
        let mut granted = tickets(&shown.granted);
        granted.sort_unstable();
        let mut first: Vec<&str> = shown.next.iter().map(String::as_str).collect();
        first.sort_unstable();
        assert_eq!(granted, first);
        assert_eq!(shown.next.len(), 4);
        assert_eq!(
            shown.waiting.iter().map(|w| w.place).collect::<Vec<_>>(),
            [1, 2]
        );
        assert!(
            shown
                .waiting
                .iter()
                .all(|w| ids.contains(&w.ticket) && !shown.next.contains(&w.ticket))
        );
        assert_eq!(shown.waiting[1].ahead[0].ticket, shown.waiting[0].ticket);
        let mut slots: Vec<(&str, &str)> = shown
            .granted
            .iter()
            .map(|grant| (grant.job.as_str(), grant.slot.as_str()))
            .collect();
        slots.sort_unstable();
        assert_eq!(
            slots,
            [
                ("new", "guaranteed"),
                ("new", "shared"),
                ("new", "shared"),
                ("new", "shared")
            ]
        );
        let grant = &shown.granted[0];
        assert!(grant.expires > grant.at, "{grant:?}");

        let full = tempfile::tempdir().unwrap();
        let home = root_path(&full);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 8\n");
        go(&home, &home, &[]);
        let working: Vec<String> = (1..=8).map(|i| format!("other-{i}")).collect();
        let terminals: Vec<(&str, &str)> =
            working.iter().map(|t| (t.as_str(), "working")).collect();
        herdr(&home, &terminals);
        let shown = read(&home, &home);
        assert!(shown.granted.is_empty(), "{shown:?}");
        assert_eq!(shown.waiting.len(), 1);
        assert_eq!((shown.running, shown.remaining), (Some(8), Some(0)));
    }

    /// Two coordinators read at once with one free slot: one grant is recorded.
    #[test]
    fn two_readers_with_one_free_slot_record_one_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        configure(&home, &[&a, &b], "[builds]\nglobal = 3\n");
        go(&home, &a, &[]);
        go(&home, &b, &[]);
        herdr(&home, &[("other-1", "working"), ("other-2", "working")]);
        File::create(home.join("slow")).unwrap();
        let readers: Vec<_> = [&a, &b]
            .iter()
            .map(|root| {
                on(&home, root, &["capacity", "--json"])
                    .stdout(std::process::Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect();
        let nexts: Vec<usize> = readers
            .into_iter()
            .map(|reader| {
                let out = reader.wait_with_output().unwrap();
                assert!(out.status.success());
                serde_json::from_slice::<Read>(&out.stdout)
                    .unwrap()
                    .next
                    .len()
            })
            .collect();
        let granted = lines(&home)
            .into_iter()
            .filter(|line| line.event == "granted")
            .count();
        assert_eq!(granted, 1);
        assert_eq!(nexts.iter().sum::<usize>(), 1, "{nexts:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_unwritable_history_grants_nothing_and_says_so() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 4\n");
        herdr(&home, &[]);
        let first = go(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, [first]);
        let file = home.join(".local/share/docket/wait-history.jsonl");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
        let before = std::fs::read(&file).unwrap();
        go(&home, &home, &[]);
        let shown = read(&home, &home);
        let paused = "Slots paused: history not saved (Permission denied (os error 13))";
        assert_eq!(shown.slots_paused.as_deref(), Some(paused));
        assert!(
            shown.next.is_empty() && shown.granted.is_empty(),
            "{shown:?}"
        );
        assert_eq!(std::fs::read(&file).unwrap(), before);
    }

    #[test]
    fn parking_releases_a_grant_and_running_builds_still_count() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 4\n");
        let id = go(&home, &home, &[]);
        herdr(&home, &[("apple-zzz", "working")]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&id));
        ok(&home, &home, &["park", "--owner"]);
        let shown = read(&home, &home);
        assert_eq!(shown.status, "parked");
        assert!(
            shown.next.is_empty() && shown.granted.is_empty(),
            "{shown:?}"
        );
        assert_eq!(shown.running, Some(1));
        let last = lines(&home)
            .into_iter()
            .rev()
            .find(|line| line.ticket == id)
            .unwrap();
        assert_eq!(last.event, "left");
    }

    #[test]
    fn an_unset_total_ranks_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "");
        herdr(&home, &[]);
        go(&home, &home, &[]);
        let shown = read(&home, &home);
        assert_eq!(shown.status, "global limit unset");
        assert!(
            shown.next.is_empty() && shown.granted.is_empty(),
            "{shown:?}"
        );
        assert!(!home.join(".local/share/docket/wait-history.jsonl").exists());
    }

    #[test]
    fn projects_sharing_a_prefix_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "apple");
        configure(&home, &[&a, &b], "[builds]\nglobal = 4\n");
        herdr(&home, &[]);
        let out = on(&home, &a, &["capacity", "--json"]).output().unwrap();
        assert!(!out.status.success());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("both use ticket prefix apple"), "{error}");
    }

    /// Decision 14: a ticket filed under an epic's earlier Go ranks with its filing day.
    #[test]
    fn a_child_filed_after_its_epics_go_ranks_from_its_filing_day() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 4\n");
        herdr(&home, &[]);
        let epic = create(&home, &home, &["--type", "epic"]);
        ok(&home, &home, &["go", &epic.id, "--owner"]);
        // Move the epic's Go back to an earlier day.
        let path = home.join(".git/docket/go").join(&epic.id);
        let mark = std::fs::read_to_string(&path).unwrap();
        let (before, rest) = mark.split_once(&format!("{}T", epic.created)).unwrap();
        let (_, after) = rest.split_once('Z').unwrap();
        let early = format!("{before}2020-01-01T00:00:00Z{after}");
        File::create(&path)
            .unwrap()
            .write_all(early.as_bytes())
            .unwrap();
        let child = create(&home, &home, &["--parent", &epic.id]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&child.id));
        let granted = lines(&home)
            .into_iter()
            .find(|line| line.event == "granted" && line.ticket == child.id)
            .unwrap();
        assert_eq!(granted.go_at, Some(format!("{}T00:00:00Z", child.created)));
    }
    /// A fake Herdr with one coordinator terminal in `root` and a `sends` log.
    fn coordinator_herdr(home: &Path, root: &Path) {
        let script = format!(
            r#"#!/bin/sh
case "$1" in
ls) echo '{{"terminals":[{{"address":"t42","state":"live"}}]}}' ;;
get) echo '{{"address":"t42","state":"live","cwd":"{root}","labels":{{"role":"coordinator"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"working"}}}}' ;;
send) echo "$*" >> "$HOME/sends"; echo '{{}}' ;;
*) exit 1 ;;
esac
"#,
            root = root.canonicalize().unwrap().display(),
        );
        std::fs::create_dir_all(home.join("bin")).unwrap();
        crate::executable::install(&home.join("bin/hc"), &script, 0o700);
    }

    /// A grant is noticed to the project's coordinator once, however many
    /// reads see it (docs/specs/build-slots.md, decision 22).
    #[test]
    fn a_grant_is_noticed_to_the_coordinator_once_across_reads() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let a = home.join("a");
        project(&home, &a, "apple");
        configure(&home, &[&a], "[builds]\nglobal = 3\n");
        go(&home, &a, &[]);
        coordinator_herdr(&home, &a);

        let first = read(&home, &a);
        let [grant] = first.granted.as_slice() else {
            panic!("one grant expected: {first:?}");
        };
        // TZ=UTC in `on`, so the expiry's clock time is the notice's.
        let start_by = grant.expires.get(11..16).expect("a clock time");
        let expected = format!(
            "send --json --if working t42 [docket] Slot granted: {}, build. Start it by {start_by}.\n",
            grant.ticket
        );
        let sends = std::fs::read_to_string(home.join("sends")).unwrap();
        assert_eq!(sends, expected);

        // Another read sees the same grant: it is not noticed again.
        let second = read(&home, &a);
        assert_eq!(second.granted.len(), 1);
        assert_eq!(
            std::fs::read_to_string(home.join("sends")).unwrap(),
            expected
        );
    }
    /// No coordinator terminal to reach: the grant is still ranked and logged,
    /// and no notice is sent or reported as a failure.
    #[test]
    fn an_unreachable_coordinator_gets_no_notice_and_the_grant_stands() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let a = home.join("a");
        project(&home, &a, "apple");
        configure(&home, &[&a], "[builds]\nglobal = 3\n");
        go(&home, &a, &[]);
        coordinator_herdr(&home, &a);
        File::create(home.join("bin/hc"))
            .unwrap()
            .write_all(b"#!/bin/sh\necho '{\"terminals\":[]}'\n")
            .unwrap();

        let shown = read(&home, &a);
        assert_eq!(shown.granted.len(), 1, "{shown:?}");
        assert!(!home.join("sends").exists(), "no coordinator, no notice");
    }

    /// Pack flow "An unused grant lapses", across processes. The grant made
    /// at 14:22 is in the history; any read from 14:32 on lapses it.
    #[test]
    fn an_unused_grant_lapses_and_its_project_waits_for_its_coordinators_read() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        configure(&home, &[&a, &b], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let apple = go(&home, &a, &[]);
        let pear = go(&home, &b, &[]);
        let data = home.join(".local/share/docket");
        std::fs::create_dir_all(&data).unwrap();
        let mut history = File::create(data.join("wait-history.jsonl")).unwrap();
        for event in ["startable", "waiting", "granted"] {
            writeln!(
                history,
                r#"{{"at":"2026-12-19T14:22:00Z","event":"{event}","project":"apple","ticket":"{apple}","job":"new"}}"#
            )
            .unwrap();
        }
        drop(history);

        // Pear's coordinator reads: apple's grant lapses and pear gets the slot.
        let shown = read(&home, &b);
        assert_eq!(shown.next, std::slice::from_ref(&pear));
        let new: Vec<(String, String)> = lines(&home)
            .into_iter()
            .skip(3)
            .map(|line| (line.event, line.ticket))
            .collect();
        let pair = |event: &str, ticket: &str| (event.to_owned(), ticket.to_owned());
        assert!(new.starts_with(&[pair("lapsed", &apple)]), "{new:?}");
        assert!(new.ends_with(&[pair("granted", &pear)]), "{new:?}");

        // Pear's build runs and ends; the slot is free, but apple is paused.
        herdr(&home, &[(&pear, "working")]);
        read(&home, &b);
        herdr(&home, &[(&pear, "done")]);
        let shown = read(&home, &b);
        assert!(shown.granted.is_empty(), "{shown:?}");
        assert_eq!(shown.running, Some(0));
        assert!(lines(&home).iter().all(|line| line.event != "seen"));

        // Apple's coordinator reads its grants: seen, then granted.
        let shown = read(&home, &a);
        assert_eq!(shown.next, std::slice::from_ref(&apple));
        let tail: Vec<(String, String)> = lines(&home)
            .into_iter()
            .rev()
            .take(2)
            .map(|line| (line.event, line.ticket))
            .collect();
        assert_eq!(tail, [pair("granted", &apple), pair("seen", &apple)]);
        read(&home, &a);
        let seen = lines(&home)
            .into_iter()
            .filter(|line| line.event == "seen")
            .count();
        assert_eq!(seen, 1, "seen once per pause");
    }
}
