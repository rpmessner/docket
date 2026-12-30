//! Machine slot settings as `docket capacity` reports them: total, guaranteed,
//! shared, and the grants and waits ranked on read from the wait history.
mod executable;
mod fixtures;
mod support;

#[cfg(test)]
mod tests {
    use docket_core::slots::{
        admission::AdmissionGrant,
        collision::{Blocker, CollisionVerdict, Missing, PullPin},
        history::{Event as HistoryEvent, History as CollisionHistory, NoticeResult, WaitLine},
    };
    use serde::{Deserialize, Serialize};
    use std::{
        collections::BTreeSet,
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
    fn legacy_parking_does_not_move_a_project_slot_into_shared() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_path(&dir);
        let me = root.display().to_string();
        let settings = format!("parked = [{:?}]\n[builds]\nglobal = 8\n", SIBLINGS[1]);
        checkout(&root, &settings, &[&me, SIBLINGS[0], SIBLINGS[1]]);
        let value = json(&root);
        assert_eq!((value.guaranteed, value.shared), (3, Some(5)));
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
        repo_running: Option<usize>,
        next: Vec<String>,
        granted: Vec<Granted>,
        waiting: Vec<Waiting>,
        #[serde(default)]
        collision_waits: std::collections::BTreeMap<String, CollisionVerdict>,
        status: String,
        remaining: Option<usize>,
        slots_paused: Option<String>,
        #[serde(default)]
        paused: Vec<String>,
        free: Option<usize>,
        #[serde(default)]
        ungranted: Vec<Ungranted>,
        #[serde(default)]
        launching: Vec<Launched>,
        ids: Option<Vec<String>>,
        excluded: Option<Excluded>,
    }

    #[derive(Debug, Deserialize)]
    struct Excluded {
        waiting_for_slot: usize,
        unclaimed: usize,
        held_by_collision: Option<usize>,
    }

    #[derive(Debug, Deserialize)]
    struct Ungranted {
        ticket: String,
        warning: String,
    }

    #[derive(Debug, Deserialize)]
    struct Granted {
        ticket: String,
        job: String,
        slot: String,
        at: String,
        expires: String,
        id: usize,
        admission: Option<AdmissionGrant>,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq)]
    struct Launched {
        ticket: String,
        id: usize,
        admission: Option<AdmissionGrant>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Waiting {
        ticket: String,
        project: String,
        job: String,
        place: Option<usize>,
        ahead: Option<Vec<Ahead>>,
        held_by: Option<WaitReason>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct WaitReason {
        kind: String,
        blockers: Option<Vec<WaitBlocker>>,
        unknown: Option<Vec<WaitBlocker>>,
        candidate: Option<bool>,
        missing: Option<Vec<String>>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct WaitBlocker {
        source: String,
        head: Option<String>,
        paths: Option<Vec<String>>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Ahead {
        ticket: String,
    }

    #[derive(Debug, Deserialize)]
    struct Line {
        event: String,
        ticket: String,
        go_at: Option<String>,
        job: String,
        #[serde(default)]
        ungranted: bool,
        #[serde(default)]
        continued: bool,
        total: Option<usize>,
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

    #[test]
    fn a_blocked_first_choice_carries_its_blockers_ahead_of_p0_without_taking_a_guarantee() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b, c) = (home.join("a"), home.join("b"), home.join("c"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        project(&home, &c, "plum");
        configure(&home, &[&a, &b, &c], "[builds]\nglobal = 4\n");
        let busy_a = scheduled_ticket(&home, &a, &[]);
        let busy_b = scheduled_ticket(&home, &b, &[]);
        let ordinary = scheduled_ticket(&home, &c, &[]);
        let urgent = scheduled_ticket(&home, &a, &["--priority", "0"]);
        let leaf = scheduled_ticket(&home, &b, &[]);
        let middle = scheduled_ticket(&home, &a, &["--blocked-by", &leaf]);
        let top = scheduled_ticket(&home, &b, &["--blocked-by", &middle]);
        ok(&home, &b, &["first", &top, "add", "--owner"]);
        herdr(&home, &[(&busy_a, "working"), (&busy_b, "working")]);
        let shown = read(&home, &a);
        assert_eq!(shown.granted.len(), 0);
        let shared = read(&home, &b).granted;
        let guaranteed = read(&home, &c).granted;
        let [grant] = shared.as_slice() else {
            panic!("expected one shared grant: {shared:?}")
        };
        assert_eq!(
            (grant.ticket.as_str(), grant.slot.as_str()),
            (leaf.as_str(), "shared")
        );
        let [grant] = guaranteed.as_slice() else {
            panic!("expected one guaranteed grant: {guaranteed:?}")
        };
        assert_eq!(
            (grant.ticket.as_str(), grant.slot.as_str()),
            (ordinary.as_str(), "guaranteed")
        );
        assert!(shown.waiting.iter().any(|wait| wait.ticket == urgent));
        ok(&home, &b, &["close", &top, "--reason", "Closed"]);
        drop(read(&home, &a));
        let next: Vec<String> = serde_json::from_str(
            &std::fs::read_to_string(home.join(".local/share/docket/first.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(next, Vec::<String>::new());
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

    /// A new ticket scheduled on the board in `root`.
    fn scheduled_ticket(home: &Path, root: &Path, extra: &[&str]) -> String {
        let id = create(home, root, extra).id;
        schedule_card(root, &id);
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

    #[derive(Default, Serialize)]
    struct HerdrLabels<'a> {
        ticket: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        role: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        scratch: Option<&'a str>,
        #[serde(rename = "docket.launch", skip_serializing_if = "Option::is_none")]
        launch: Option<&'a str>,
    }

    #[derive(Serialize)]
    struct HerdrTerminal<'a> {
        address: String,
        state: &'static str,
        labels: HerdrLabels<'a>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<HerdrStatus<'a>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        created_ms: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        turn: Option<u64>,
    }

    #[derive(Serialize)]
    struct HerdrStatus<'a> {
        state: &'a str,
    }

    /// A fake Herdr whose terminals carry `ticket` labels with turn `state`s.
    fn herdr(home: &Path, terminals: &[(&str, &str)]) {
        herdr_with_labels(
            home,
            terminals.iter().map(|(ticket, state)| {
                (
                    HerdrLabels {
                        ticket,
                        ..HerdrLabels::default()
                    },
                    Some(*state),
                )
            }),
        );
    }

    fn herdr_with_labels<'a>(
        home: &Path,
        terminals: impl IntoIterator<Item = (HerdrLabels<'a>, Option<&'a str>)>,
    ) {
        install_herdr(
            home,
            terminals
                .into_iter()
                .enumerate()
                .map(|(i, (labels, state))| HerdrTerminal {
                    address: format!("t{i}"),
                    state: "live",
                    labels,
                    status: state.map(|state| HerdrStatus { state }),
                    created_ms: None,
                    turn: None,
                }),
        );
    }

    #[test]
    fn putting_aside_an_unused_grant_frees_it_but_a_begun_build_can_get_a_fix_round() {
        use docket_core::column::{Actor, Event, Run};
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let root = home.join("apple");
        project(home, &root, "apple");
        configure(home, &[&root], "[builds]\nglobal = 1\n");
        herdr(home, &[]);
        let first = scheduled_ticket(home, &root, &["--priority", "1"]);
        let second = scheduled_ticket(home, &root, &[]);
        let granted = read(home, &root).granted;
        assert_eq!(granted[0].ticket, first);
        move_saved_card(&root, &first, Event::PutAside, Actor::Owner, Run::Idle);
        let after = read(home, &root);
        assert_eq!(after.granted[0].ticket, second);
        assert!(after.waiting.iter().all(|job| job.ticket != first));
        let old = granted[0].id.to_string();
        assert!(
            !on(home, &root, &["slot", "redeem", &first, "new", &old])
                .output()
                .unwrap()
                .status
                .success()
        );

        herdr(home, &[(&second, "working")]);
        assert_eq!(read(home, &root).running, Some(1));
        ok(
            home,
            &root,
            &["column", "wait", &second, "--reason", "Await logs"],
        );
        assert_eq!(read(home, &root).running, Some(1));
        herdr(home, &[(&second, "done")]);
        ok(home, &root, &["column", "clear", &second]);
        ok(
            home,
            &root,
            &["slot", "ask", &second, "fix_round", "--json"],
        );
        assert_eq!(read(home, &root).granted[0].ticket, second);
    }

    fn herdr_turn(home: &Path, ticket: &str, state: &str, created_ms: u64, turn: u64) {
        launch_turn(home, ticket, state, created_ms, turn, None);
    }

    fn launch_turn(
        home: &Path,
        ticket: &str,
        state: &str,
        created_ms: u64,
        turn: u64,
        launch: Option<&str>,
    ) {
        install_herdr(
            home,
            [HerdrTerminal {
                address: "t0".to_owned(),
                state: "live",
                labels: HerdrLabels {
                    ticket,
                    launch,
                    ..HerdrLabels::default()
                },
                status: Some(HerdrStatus { state }),
                created_ms: Some(created_ms),
                turn: Some(turn),
            }],
        );
    }

    fn install_herdr<'a>(home: &Path, terminals: impl IntoIterator<Item = HerdrTerminal<'a>>) {
        let replies: Vec<String> = terminals
            .into_iter()
            .map(|terminal| {
                let reply = serde_json::to_string(&terminal).unwrap();
                format!("{}) echo '{reply}' ;;", terminal.address)
            })
            .collect();
        let list: Vec<String> = (0..replies.len())
            .map(|i| format!(r#"{{"address":"t{i}","state":"live"}}"#))
            .collect();
        let script = format!(
            "#!/bin/sh\n[ -f \"$HOME/slow\" ] && sleep 0.3\ncase \"$1\" in\nls) echo '{{\"terminals\":[{}]}}' ;;\nget) case \"$2\" in\n{}\n*) exit 1 ;;\nesac ;;\n*) exit 1 ;;\nesac\n",
            list.join(","),
            replies.join("\n")
        );
        std::fs::create_dir_all(home.join("bin")).unwrap();
        crate::executable::install(&home.join("bin/hc"), &script, 0o700);
    }

    fn git(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(root)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            std::str::from_utf8(&out.stderr).unwrap()
        );
        String::from_utf8(out.stdout).unwrap().trim_end().to_owned()
    }

    #[test]
    fn a_slot_read_in_a_worktree_does_not_grant_a_ticket_closed_in_main() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (main, worktree) = (home.join("main"), home.join("worktree"));
        project(&home, &main, "apple");
        configure(&home, &[&main], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        // The stale checkout still has the child's Ready move in Git.
        let epic = create(&home, &main, &["--type", "epic"]).id;
        let closed = scheduled_ticket(&home, &main, &["--parent", &epic]);
        git(&main, &["add", "docket.toml", "tickets"]);
        git(&main, &["commit", "-m", "Ready child"]);
        git(
            &main,
            &["worktree", "add", "--detach", worktree.to_str().unwrap()],
        );
        ok(
            &home,
            &main,
            &["close", &closed, "--reason", "Closed in main"],
        );
        assert!(read(&home, &main).granted.is_empty());

        let from_worktree = read(&home, &worktree);
        assert!(from_worktree.granted.is_empty(), "{from_worktree:?}");
        assert_eq!(from_worktree.free, Some(1));
        assert_eq!(from_worktree.excluded.unwrap().unclaimed, 0);
        assert!(lines(&home).iter().all(|line| line.ticket != closed));
    }

    const PULL_URL: &str = "https://github.com/example/docket/pull/425";

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ForgePull<'a> {
        #[serde(flatten)]
        pin: PullPin,
        title: &'a str,
        body: String,
        is_draft: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        changed_files: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        files: Option<Vec<ForgeFile<'a>>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        state: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        merge_commit: Option<MergeCommit<'a>>,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ForgeFile<'a> {
        path: &'a str,
        change_type: &'a str,
    }

    #[derive(Serialize)]
    struct MergeCommit<'a> {
        oid: &'a str,
    }

    fn forge_pull(branch: &str, head: &str, target: &str, base: &str) -> ForgePull<'static> {
        ForgePull {
            pin: PullPin {
                url: PULL_URL.into(),
                number: 425,
                head_ref_name: branch.into(),
                head_ref_oid: head.into(),
                base_ref_name: target.into(),
                base_ref_oid: base.into(),
                cross_repo: false,
            },
            title: "Fixture PR",
            body: String::new(),
            is_draft: false,
            changed_files: None,
            files: None,
            state: None,
            merge_commit: None,
        }
    }

    fn write_fixture(path: &Path, text: impl AsRef<[u8]>) {
        File::create(path)
            .unwrap()
            .write_all(text.as_ref())
            .unwrap();
    }

    fn pull_roster(home: &Path, rows: &[ForgePull<'_>]) {
        serde_json::to_writer(File::create(home.join("pulls.json")).unwrap(), rows).unwrap();
        crate::executable::install(
            &home.join("bin/gh"),
            "#!/bin/sh\n[ \"$1 $2\" = 'pr list' ] || exit 1\ncase \" $* \" in\n*' --state all '*) cat \"$HOME/closed-pulls.json\" ;;\n*) cat \"$HOME/pulls.json\" ;;\nesac\n",
            0o700,
        );
    }

    fn collision_project(home: &Path, root: &Path) -> String {
        project(home, root, "docket");
        configure(home, &[root], "[builds]\nglobal = 3\n");
        herdr(home, &[]);
        git(root, &["add", "docket.toml"]);
        git(root, &["commit", "-qm", "base"]);
        let base = git(root, &["rev-parse", "HEAD"]);
        git(
            root,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/docket.git",
            ],
        );
        git(root, &["update-ref", "refs/remotes/origin/main", &base]);
        git(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        base
    }

    fn collision_ticket(home: &Path, root: &Path, path: &str, priority: &str) -> String {
        let body = super::fixtures::proposal().replace(
            "## Touches\n",
            &format!("## Touches\nPaths:\n- `{path}`\n\n"),
        );
        go_ticket(home, root, &body, priority)
    }

    fn go_ticket(home: &Path, root: &Path, body: &str, priority: &str) -> String {
        let id = serde_json::from_slice::<Created>(&ok(
            home,
            root,
            &[
                "new",
                "Work",
                "--body",
                body,
                "--priority",
                priority,
                "--json",
            ],
        ))
        .unwrap()
        .id;
        schedule_card(root, &id);
        id
    }

    fn started_collision_build(
        home: &Path,
        root: &Path,
        base: &str,
        design: bool,
    ) -> (String, String, PathBuf) {
        let ticket = if design {
            let body = super::fixtures::proposal()
                .replace("## Touches\n", "## Touches\nPaths:\n- shared.rs\n\n")
                .replace("## Visual change\nNo", "## Visual change\nYes");
            let id = serde_json::from_slice::<Created>(&ok(
                home,
                root,
                &[
                    "new", "Design", "--body", &body, "--labels", "design", "--json",
                ],
            ))
            .unwrap()
            .id;
            schedule_card(root, &id);
            id
        } else {
            collision_ticket(home, root, "shared.rs", "0")
        };
        let grant = grant_id(home, root, &ticket);
        let kind = if design { "design_round" } else { "new" };
        ok(home, root, &["slot", "redeem", &ticket, kind, &grant]);
        let branch = format!("feat/{ticket}-work");
        let tree = home.join(&ticket);
        git(
            root,
            &[
                "worktree",
                "add",
                "-qb",
                &branch,
                tree.to_str().unwrap(),
                base,
            ],
        );
        launch_turn(home, &ticket, "working", 42, 0, Some(&grant));
        assert_eq!(read(home, root).running, Some(1));
        assert!(
            lines(home)
                .iter()
                .any(|line| line.event == "started" && line.ticket == ticket && line.job == kind)
        );
        (ticket, branch, tree)
    }

    #[test]
    fn a_retired_design_releases_its_claim_when_the_build_is_gone() {
        a_retired_design_stops_blocking(false);
    }

    #[test]
    fn the_build_after_a_design_pick_also_releases_retired_rivals() {
        a_retired_design_stops_blocking(true);
    }

    fn a_retired_design_stops_blocking(after_pick: bool) {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, branch, tree) = started_collision_build(&home, &root, &base, true);
        ok(
            &home,
            &root,
            &["hold", &ticket, "--reason", "Review the design."],
        );
        build_loop(
            &root,
            &ticket,
            &branch,
            &tree,
            &base,
            &format!("- Retiring design tip: {base}\n"),
        );
        let candidate = collision_ticket(&home, &root, "shared.rs", "1");
        if after_pick {
            herdr_turn(&home, &candidate, "done", 43, 1);
            ok(&home, &root, &["slot", "ask", &candidate, "after_pick"]);
        } else {
            herdr(&home, &[]);
        }
        let blocked = read(&home, &root);
        assert!(
            blocked.granted.is_empty(),
            "retire is only intent while the worktree exists"
        );
        let CollisionVerdict::ExactOverlap { blockers, unknown } =
            &blocked.collision_waits[&candidate]
        else {
            panic!("expected overlap: {blocked:?}");
        };
        assert_eq!(
            blockers
                .iter()
                .map(|blocker| blocker.source.as_str())
                .collect::<Vec<_>>(),
            [ticket.as_str()]
        );
        assert!(unknown.iter().all(|blocker| blocker.source != candidate));
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &candidate),
            Some(blocked.collision_waits[&candidate].clone().compacted()),
            "the history keeps blockers as sources only"
        );
        git(&root, &["worktree", "remove", tree.to_str().unwrap()]);
        assert!(
            read(&home, &root).granted.is_empty(),
            "the unarchived branch still exists"
        );
        git(
            &root,
            &["branch", "-m", &branch, &format!("archive/{branch}")],
        );
        herdr(&home, &[(&ticket, "done"), (&candidate, "done")]);
        assert!(
            read(&home, &root).granted.is_empty(),
            "the retired ticket still has a live terminal"
        );
        if after_pick {
            herdr_turn(&home, &candidate, "done", 43, 1);
        } else {
            herdr(&home, &[]);
        }
        build_loop(&root, &ticket, &branch, &tree, &base, "");
        assert!(
            read(&home, &root).granted.is_empty(),
            "an open ticket without retire evidence stays claimed"
        );
        build_loop(
            &root,
            &ticket,
            &branch,
            &tree,
            &base,
            &format!("- Retiring design tip: {base}\n"),
        );
        let after = read(&home, &root);
        assert_eq!(tickets(&after.granted), [candidate.as_str()], "{after:?}");
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &candidate),
            Some(CollisionVerdict::Clear)
        );
    }

    fn build_loop(root: &Path, ticket: &str, branch: &str, tree: &Path, base: &str, ending: &str) {
        let folder = root.join("builds").join(ticket);
        std::fs::create_dir_all(&folder).unwrap();
        write_fixture(
            &folder.join("loop.md"),
            format!(
                "# Loop: {ticket}\n- Build name: fixture\n- Tickets: {ticket}\n- Worktree: {}\n\
             - Branch: {branch}\n- Base SHA: {base}\n- Coordinator: t1\n- Author: coordinator\n{ending}",
                tree.display()
            ),
        );
    }

    #[test]
    fn a_build_prepared_after_retire_keep_gets_a_new_grant() {
        rebuilt_ticket("fix_round", true);
    }

    #[test]
    fn a_build_prepared_after_abandon_does_not_inherit_old_paths() {
        rebuilt_ticket("resume", false);
    }

    #[test]
    fn a_build_prepared_with_two_saved_worktrees_gets_a_new_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, _, old_tree) = started_collision_build(&home, &root, &base, false);
        write_fixture(&old_tree.join("shared.rs"), "saved work");
        git(&old_tree, &["add", "shared.rs"]);
        git(&old_tree, &["commit", "-qm", "saved work"]);
        launch_turn(&home, &ticket, "done", 42, 1, None);
        read(&home, &root);
        ok(&home, &root, &["slot", "ask", &ticket, "resume"]);
        let grant = grant_id(&home, &root, &ticket);
        ok(&home, &root, &["slot", "redeem", &ticket, "resume", &grant]);
        launch_turn(&home, &ticket, "working", 42, 1, Some(&grant));
        assert_eq!(read(&home, &root).running, Some(1));
        launch_turn(&home, &ticket, "done", 42, 2, Some(&grant));
        read(&home, &root);
        herdr(&home, &[]);
        let events = lines(&home);
        assert!(
            events.iter().any(|line| {
                line.ticket == ticket && line.event == "freed" && line.job == "resume"
            }),
            "{events:?}"
        );
        age_wait_history(&home, "2026-01-01T00:00:00Z".parse().unwrap());
        ok(
            &home,
            &root,
            &["update", &ticket, "--body", super::fixtures::proposal()],
        );

        let branch = format!("test/{ticket}-replacement");
        let replacement = home.join("replacement");
        for (branch, tree) in [
            (format!("wip/{ticket}-saved"), home.join("saved")),
            (branch.clone(), replacement.clone()),
        ] {
            git(
                &root,
                &[
                    "worktree",
                    "add",
                    "-qb",
                    &branch,
                    tree.to_str().unwrap(),
                    &base,
                ],
            );
        }
        build_loop(
            &root,
            &ticket,
            &branch,
            &replacement,
            &base,
            "- Stage log: {\"at\":\"2026-01-02T00:00:00Z\",\"kind\":\"stage\",\"from\":\"select\",\"to\":\"prepare\",\"graph\":\"allowed\"}\n",
        );
        reschedule_card(&root, &ticket);
        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [ticket.as_str()], "{shown:?}");
        assert_eq!(shown.granted[0].job, "new", "{shown:?}");
        let pin = shown.granted[0].admission.as_ref().unwrap();
        assert!(!pin.footprint.complete, "prose intent is still unknown");
        assert!(pin.footprint.paths.contains("shared.rs"), "{pin:?}");
        ok(
            &home,
            &root,
            &["slot", "redeem", &ticket, "new", &pin.id.to_string()],
        );
    }

    fn rebuilt_ticket(old_job: &str, retired: bool) {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, branch, tree) = started_collision_build(&home, &root, &base, false);
        write_fixture(&tree.join("shared.rs"), "old work");
        git(&tree, &["add", "shared.rs"]);
        git(&tree, &["commit", "-qm", "old work"]);
        herdr_turn(&home, &ticket, "done", 42, 1);
        read(&home, &root);
        ok(&home, &root, &["slot", "ask", &ticket, old_job]);
        assert_eq!(read(&home, &root).granted[0].job, old_job);
        herdr(&home, &[]);
        git(&root, &["worktree", "remove", tree.to_str().unwrap()]);
        let old_stage = if retired {
            git(
                &root,
                &["branch", "-m", &branch, &format!("archive/{branch}")],
            );
            "retire --keep follow-up"
        } else {
            git(&root, &["branch", &format!("wip/{ticket}-old"), &branch]);
            "abandoned attempt"
        };
        ok(
            &home,
            &root,
            &["update", &ticket, "--body", super::fixtures::proposal()],
        );
        let now = jiff::Timestamp::now();
        age_wait_history(
            &home,
            now.checked_sub(jiff::Span::new().seconds(30)).unwrap(),
        );
        let ended_at = now.checked_sub(jiff::Span::new().seconds(20)).unwrap();
        let prepared_at = now.checked_sub(jiff::Span::new().seconds(10)).unwrap();
        let new_branch = format!("feat/{ticket}-new");
        git(
            &root,
            &[
                "worktree",
                "add",
                "-qb",
                &new_branch,
                tree.to_str().unwrap(),
                &base,
            ],
        );
        let stages = format!(
            "- Stage log: {{\"at\":\"{ended_at}\",\"kind\":\"stage\",\"to\":\"end\",\"evidence\":\"{old_stage}\"}}\n\
             - Stage log: {{\"at\":\"{prepared_at}\",\"kind\":\"stage\",\"from\":\"select\",\"to\":\"prepare\",\"graph\":\"allowed\"}}\n"
        );
        if !retired {
            build_loop(&root, &ticket, &branch, &tree, &base, &stages);
            let unverified = read(&home, &root);
            assert!(unverified.granted.iter().all(|grant| grant.job == old_job));
            assert!(
                lines(&home)
                    .iter()
                    .any(|line| line.event == "revoked" && line.job == old_job)
            );
        }
        build_loop(&root, &ticket, &new_branch, &tree, &base, &stages);
        reschedule_card(&root, &ticket);
        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [ticket.as_str()], "{shown:?}");
        let grant = &shown.granted[0];
        assert_eq!(grant.job, "new", "{shown:?}");
        let pin = grant.admission.as_ref().unwrap();
        assert!(
            !pin.footprint.complete,
            "prose intent is still unknown: {pin:?}"
        );
        assert!(pin.footprint.paths.is_empty(), "{pin:?}");
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &ticket),
            Some(CollisionVerdict::UnknownFootprint {
                candidate: true,
                blockers: vec![]
            }),
        );
        let grant_id = if retired {
            assert_eq!(read(&home, &root).granted[0].job, "new");
            pin.id.to_string()
        } else {
            grant_with_fresh_paths(&home, &root, &ticket, &tree)
        };
        ok(&home, &root, &["slot", "redeem", &ticket, "new", &grant_id]);
        launch_turn(&home, &ticket, "working", 43, 0, Some(&grant_id));
        assert_eq!(read(&home, &root).running, Some(1));
        launch_turn(&home, &ticket, "done", 43, 1, Some(&grant_id));
        read(&home, &root);
        ok(&home, &root, &["slot", "ask", &ticket, "fix_round"]);
        assert_eq!(read(&home, &root).granted[0].job, "fix_round");
    }

    /// An earlier retired loop must not bar fresh work after owner rescheduling.
    #[test]
    fn a_rescheduled_ticket_left_at_stage_end_by_retire_keep_gets_a_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        project(&home, &root, "ex");
        configure(&home, &[&root], "[builds]\nglobal = 2\n");
        herdr(&home, &[]);
        let ticket = scheduled_ticket(&home, &root, &[]);
        let grant = read(&home, &root).granted[0].id.to_string();
        ok(&home, &root, &["slot", "redeem", &ticket, "new", &grant]);
        launch_turn(&home, &ticket, "working", 42, 0, Some(&grant));
        assert_eq!(read(&home, &root).running, Some(1));
        launch_turn(&home, &ticket, "done", 42, 1, Some(&grant));
        read(&home, &root);
        ok(&home, &root, &["slot", "ask", &ticket, "fix_round"]);
        let round = read(&home, &root).granted[0].id.to_string();
        ok(
            &home,
            &root,
            &["slot", "redeem", &ticket, "fix_round", &round],
        );
        launch_turn(&home, &ticket, "working", 42, 2, Some(&round));
        assert_eq!(read(&home, &root).running, Some(1));
        launch_turn(&home, &ticket, "done", 42, 3, Some(&round));
        read(&home, &root);
        herdr(&home, &[]);
        build_loop(
            &root,
            &ticket,
            &format!("feat/{ticket}"),
            &home.join("gone"),
            "866e108aaea2865ea736562e48ab9b2b19b5f1df",
            "- Stage log: {\"at\":\"2026-01-02T00:00:00Z\",\"kind\":\"stage\",\"to\":\"end\",\"evidence\":\"retire --keep follow-up\"}\n",
        );
        reschedule_card(&root, &ticket);
        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [ticket.as_str()], "{shown:?}");
        assert_eq!(shown.granted[0].job, "new", "{shown:?}");
    }

    #[test]
    fn a_build_prepared_after_retiring_a_legacy_paused_build_ranks_as_new() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "1");
        herdr_turn(&home, &ticket, "done", 42, 1);
        let stop = stop_card(&home, &root, &ticket);
        assert_eq!(read(&home, &root).paused, [ticket.as_str()]);
        herdr(&home, &[]);
        resume_card(&home, &root, &ticket, &stop);

        let now = jiff::Timestamp::now();
        age_wait_history(
            &home,
            now.checked_sub(jiff::Span::new().seconds(30)).unwrap(),
        );
        let retired_at = now.checked_sub(jiff::Span::new().seconds(20)).unwrap();
        let prepared_at = now.checked_sub(jiff::Span::new().seconds(10)).unwrap();
        let branch = format!("feat/{ticket}-new");
        let tree = home.join(&ticket);
        git(
            &root,
            &[
                "worktree",
                "add",
                "-qb",
                &branch,
                tree.to_str().unwrap(),
                &base,
            ],
        );
        let stages = format!(
            "- Stage log: {{\"at\":\"{retired_at}\",\"kind\":\"stage\",\"to\":\"end\",\"evidence\":\"retire --keep follow-up\"}}\n\
             - Stage log: {{\"at\":\"{prepared_at}\",\"kind\":\"stage\",\"from\":\"select\",\"to\":\"prepare\",\"graph\":\"allowed\"}}\n"
        );
        build_loop(&root, &ticket, &branch, &tree, &base, &stages);

        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [ticket.as_str()], "{shown:?}");
        assert_eq!(shown.granted[0].job, "new", "{shown:?}");
        assert_eq!(shown.next, [ticket]);
    }

    fn grant_with_fresh_paths(home: &Path, root: &Path, ticket: &str, tree: &Path) -> String {
        let body = super::fixtures::proposal()
            .replace("## Touches\n", "## Touches\nPaths:\n- planned.rs\n\n");
        ok(home, root, &["update", ticket, "--body", &body]);
        write_fixture(&tree.join("fresh.rs"), "new work");
        git(tree, &["add", "fresh.rs"]);
        git(tree, &["commit", "-qm", "new work"]);
        assert!(
            read(home, root).granted.is_empty(),
            "the old scope must be revoked"
        );
        let shown = read(home, root);
        assert_eq!(tickets(&shown.granted), [ticket], "{shown:?}");
        let grant = &shown.granted[0];
        assert_eq!(grant.job, "new");
        let pin = grant.admission.as_ref().unwrap();
        assert!(pin.footprint.complete, "{pin:?}");
        assert_eq!(
            pin.footprint.paths,
            ["fresh.rs".to_owned(), "planned.rs".to_owned()].into()
        );
        pin.id.to_string()
    }

    fn age_wait_history(home: &Path, at: jiff::Timestamp) {
        let history = home.join(".local/share/docket/wait-history.jsonl");
        let prior = std::fs::read_to_string(&history).unwrap();
        let prior = prior
            .lines()
            .map(|line| {
                let mut line: WaitLine = serde_json::from_str(line).unwrap();
                line.at = at;
                serde_json::to_string(&line).unwrap()
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_fixture(&history, format!("{prior}\n"));
    }

    #[test]
    fn a_reported_build_prepared_before_the_journal_can_still_resume() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "live.rs", "1");
        let branch = format!("feat/{ticket}-reported");
        let tree = home.join(&ticket);
        git(
            &root,
            &[
                "worktree",
                "add",
                "-qb",
                &branch,
                tree.to_str().unwrap(),
                &base,
            ],
        );
        build_loop(
            &root,
            &ticket,
            &branch,
            &tree,
            &base,
            "- Stage log: {\"at\":\"2026-01-03T00:00:00Z\",\"kind\":\"stage\",\"from\":\"select\",\"to\":\"prepare\",\"graph\":\"allowed\"}\n\
             - Stage log: {\"at\":\"2026-01-03T00:01:00Z\",\"kind\":\"stage\",\"from\":\"prepare\",\"to\":\"build\",\"graph\":\"allowed\"}\n",
        );
        write_fixture(
            &root.join("builds").join(&ticket).join("report.md"),
            "first report",
        );
        ok(&home, &root, &["slot", "ask", &ticket, "resume"]);
        let history = home.join(".local/share/docket/wait-history.jsonl");
        let current = std::fs::read_to_string(&history).unwrap();
        let current = current
            .lines()
            .filter(|line| {
                let entry: WaitLine = serde_json::from_str(line).unwrap();
                entry.job == docket_core::slots::JobKind::Resume || entry.ticket != ticket
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_fixture(&history, format!("{current}\n"));
        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [ticket.as_str()], "{shown:?}");
        assert_eq!(shown.granted[0].job, "resume");
    }

    #[test]
    fn unknown_candidates_serialize_on_the_same_target() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = scheduled_ticket(&home, &root, &[]);
        assert_eq!(read(&home, &root).next, [ticket.as_str()]);
        let other = scheduled_ticket(&home, &root, &[]);
        let shown = read(&home, &root);
        assert_eq!(shown.next, [ticket.as_str()]);
        let CollisionVerdict::UnknownFootprint {
            candidate: true,
            blockers,
        } = &shown.collision_waits[&other]
        else {
            panic!("{shown:?}")
        };
        assert_eq!(
            blockers
                .iter()
                .map(|blocker| blocker.source.as_str())
                .collect::<Vec<_>>(),
            [ticket.as_str()]
        );
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &ticket),
            Some(CollisionVerdict::UnknownFootprint {
                candidate: true,
                blockers: vec![]
            }),
        );
    }

    #[test]
    fn a_recorded_retire_keeps_a_detached_build_worktree_claimed() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, branch, tree) = started_collision_build(&home, &root, &base, true);
        ok(
            &home,
            &root,
            &["hold", &ticket, "--reason", "Review the design."],
        );
        let stage = |reason| {
            format!(
                "- Stage log: {{\"at\":\"2026-12-22T00:00:00Z\",\"kind\":\"stage\",\"to\":\"end\",\
             \"reason\":\"{reason}\",\"evidence\":\"retire --design-round\"}}\n"
            )
        };
        build_loop(
            &root,
            &ticket,
            &branch,
            &tree,
            &base,
            &stage("retired without a pull request"),
        );
        git(&tree, &["switch", "-q", "--detach"]);
        git(&root, &["branch", "-d", &branch]);
        herdr(&home, &[]);
        let candidate = collision_ticket(&home, &root, "shared.rs", "1");
        let still_there = read(&home, &root);
        assert!(still_there.granted.is_empty(), "{still_there:?}");
        git(&root, &["worktree", "remove", tree.to_str().unwrap()]);
        build_loop(
            &root,
            &ticket,
            &branch,
            &tree,
            &base,
            &stage("design round retired"),
        );
        assert_eq!(read(&home, &root).next, [candidate]);
    }

    #[test]
    fn a_closed_build_releases_only_after_its_merged_pull_lands() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, branch, tree) = started_collision_build(&home, &root, &base, false);
        write_fixture(&tree.join("shared.rs"), "merged work\n");
        git(&tree, &["add", "shared.rs"]);
        git(&tree, &["commit", "-qm", "work"]);
        let head = git(&tree, &["rev-parse", "HEAD"]);
        let mut pin = forge_pull(&branch, &head, "main", &base);
        pull_roster(&home, std::slice::from_ref(&pin));
        git(&root, &["worktree", "remove", tree.to_str().unwrap()]);
        git(&root, &["branch", "-D", &branch]);
        herdr(&home, &[]);
        ok(&home, &root, &["close", &ticket, "--reason", "Merged"]);
        let candidate = collision_ticket(&home, &root, "shared.rs", "1");
        assert!(read(&home, &root).next.is_empty(), "the pull is still open");
        pin.state = Some("MERGED");
        pin.merge_commit = Some(MergeCommit { oid: &head });
        serde_json::to_writer(
            File::create(home.join("closed-pulls.json")).unwrap(),
            &[pin],
        )
        .unwrap();
        pull_roster(&home, &[]);
        assert!(
            read(&home, &root).next.is_empty(),
            "the target hasn't seen the merge"
        );
        git(&root, &["update-ref", "refs/remotes/origin/main", &head]);
        let after = read(&home, &root);
        assert_eq!(after.next, [candidate], "{after:?}");
    }

    #[test]
    fn a_closed_ticket_with_a_leftover_unmerged_branch_stops_blocking() {
        leftover_branch_claim(false);
    }

    #[test]
    fn a_closed_ticket_whose_leftover_branch_has_an_open_pull_still_blocks() {
        leftover_branch_claim(true);
    }

    /// The first build merged and its branch is gone; a second
    /// `<kind>/<ticket>-<slug>` branch remains from a pull closed unmerged.
    fn leftover_branch_claim(open_pull: bool) {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, branch, tree) = started_collision_build(&home, &root, &base, false);
        git(&root, &["worktree", "remove", tree.to_str().unwrap()]);
        git(&root, &["branch", "-D", &branch]);
        let leftover = format!("fix/{ticket}-second-try");
        git(&root, &["branch", &leftover, &base]);
        herdr(&home, &[]);
        ok(&home, &root, &["close", &ticket, "--reason", "Merged"]);
        let candidate = collision_ticket(&home, &root, "shared.rs", "1");
        if open_pull {
            let pin = forge_pull(&leftover, &base, "main", &base);
            pull_roster(&home, std::slice::from_ref(&pin));
        } else {
            pull_roster(&home, &[]);
        }
        let after = read(&home, &root);
        if open_pull {
            assert!(after.next.is_empty(), "{after:?}");
        } else {
            assert_eq!(after.next, [candidate], "{after:?}");
        }
    }

    fn observed_verdict(
        home: &Path,
        event: HistoryEvent,
        ticket: &str,
    ) -> Option<CollisionVerdict> {
        CollisionHistory::new(&home.join(".local/share/docket"))
            .read()
            .unwrap()
            .into_iter()
            .rev()
            .filter(|line| line.event == event && line.ticket == ticket)
            .find_map(|line| line.collision.map(|evidence| evidence.verdict))
    }

    fn exact(home: &Path, event: HistoryEvent, id: &str) -> Vec<Blocker> {
        let Some(CollisionVerdict::ExactOverlap { blockers, .. }) =
            observed_verdict(home, event, id)
        else {
            panic!("missing exact overlap for {id}");
        };
        blockers
    }

    const FORGE_ONLY_HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    fn forge_only_pull<'a>(base: &str, path: &'a str) -> ForgePull<'a> {
        ForgePull {
            changed_files: Some(1),
            files: Some(vec![ForgeFile {
                path,
                change_type: "MODIFIED",
            }]),
            ..forge_pull("pull-425", FORGE_ONLY_HEAD, "main", base)
        }
    }

    #[test]
    fn a_forge_only_records_pull_does_not_block_a_disjoint_code_build() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let candidate = collision_ticket(&home, &root, "shared.rs", "0");
        pull_roster(&home, &[forge_only_pull(&base, "tickets/other.md")]);
        let after = read(&home, &root);
        assert_eq!(tickets(&after.granted), [candidate.as_str()], "{after:?}");
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &candidate),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn a_forge_only_pull_blocks_exact_code_overlaps() {
        let path = "shared.rs";
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let candidate = collision_ticket(&home, &root, path, "0");
        pull_roster(&home, &[forge_only_pull(&base, path)]);
        let after = read(&home, &root);
        assert!(after.granted.is_empty(), "{after:?}");
        assert_eq!(
            after.collision_waits[&candidate],
            CollisionVerdict::ExactOverlap {
                blockers: vec![Blocker {
                    source: PULL_URL.into(),
                    head: Some(FORGE_ONLY_HEAD.into()),
                    paths: [path.to_owned()].into(),
                }],
                unknown: vec![],
            }
        );
    }

    #[test]
    fn a_records_pull_does_not_block_a_new_build_with_unknown_paths() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let candidate = go_ticket(&home, &root, super::fixtures::proposal(), "0");
        pull_roster(&home, &[forge_only_pull(&base, "tickets/other.md")]);
        let after = read(&home, &root);
        assert_eq!(tickets(&after.granted), [candidate.as_str()], "{after:?}");
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &candidate),
            Some(CollisionVerdict::UnknownFootprint {
                candidate: true,
                blockers: vec![],
            })
        );
    }

    #[test]
    fn a_records_pull_does_not_block_exact_overlaps_on_record_paths() {
        for path in ["tickets/other.md", "builds/other/brief.md"] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            let root = home.join("repo");
            let base = collision_project(&home, &root);
            enforce(&home, &root);
            let candidate = collision_ticket(&home, &root, path, "0");
            pull_roster(&home, &[forge_only_pull(&base, path)]);
            let after = read(&home, &root);
            assert_eq!(tickets(&after.granted), [candidate.as_str()], "{after:?}");
            let pin = after.granted.first().unwrap().admission.as_ref().unwrap();
            assert!(pin.footprint.complete);
            assert!(pin.footprint.paths.is_empty());
        }
    }

    #[test]
    fn a_forge_only_pull_without_complete_paths_stays_unknown() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let candidate = collision_ticket(&home, &root, "shared.rs", "0");
        let complete = || forge_only_pull(&base, "tickets/other.md");
        for pull in [
            ForgePull {
                changed_files: Some(0),
                files: None,
                ..complete()
            },
            ForgePull {
                changed_files: Some(2),
                ..complete()
            },
            ForgePull {
                files: Some(vec![ForgeFile {
                    path: "tickets/other.md",
                    change_type: "RENAMED",
                }]),
                ..complete()
            },
        ] {
            pull_roster(&home, &[pull]);
            let after = read(&home, &root);
            assert!(after.granted.is_empty(), "{after:?}");
            assert_eq!(
                after.collision_waits[&candidate],
                CollisionVerdict::UnknownFootprint {
                    candidate: false,
                    blockers: vec![Blocker {
                        source: PULL_URL.into(),
                        head: Some(FORGE_ONLY_HEAD.into()),
                        paths: BTreeSet::new(),
                    }],
                }
            );
        }
    }

    #[test]
    fn collision_evidence_does_not_change_actual_grants() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        let path = "crates/docket-cli/src/pull.rs";
        git(&root, &["switch", "-qc", "pull-425"]);
        std::fs::create_dir_all(root.join("crates/docket-cli/src")).unwrap();
        write_fixture(&root.join(path), "change from #425\n");
        git(&root, &["add", path]);
        git(&root, &["commit", "-qm", "pull 425"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        let a = collision_ticket(&home, &root, path, "0");
        let b = collision_ticket(&home, &root, path, "1");
        let c = collision_ticket(&home, &root, "crates/docket-cli/src/Pull.rs", "2");
        pull_roster(&home, &[]);
        let baseline = read(&home, &root);
        assert_eq!(baseline.next, [a.as_str(), b.as_str(), c.as_str()]);
        std::fs::remove_file(home.join(".local/share/docket/wait-history.jsonl")).unwrap();
        pull_roster(
            &home,
            &[ForgePull {
                is_draft: true,
                ..forge_pull("pull-425", &head, "main", &base)
            }],
        );
        let scored = read(&home, &root);
        assert_eq!(scored.next, baseline.next);
        assert_eq!(tickets(&scored.granted), tickets(&baseline.granted));
        let capacity = capacity_rows(&home);
        let current = capacity.last().unwrap();
        let alternate = current.counterfactual.as_ref().unwrap();
        assert_eq!(alternate.free_after, 2);
        assert_eq!(recorded_tickets(&alternate.grants), [c.as_str()]);
        for candidate in [&a, &b] {
            let blockers = exact(&home, HistoryEvent::Granted, candidate);
            let blocker = blockers.first().unwrap();
            assert_eq!(blocker.source, PULL_URL);
            assert_eq!(blocker.paths, [path.to_owned()].into());
        }
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &c),
            Some(CollisionVerdict::Clear)
        );
    }

    fn capacity_files(home: &Path) -> Vec<PathBuf> {
        let mut paths: Vec<_> = std::fs::read_dir(home.join(".local/share/docket/wait-capacity"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        paths.sort();
        paths
    }

    #[derive(Debug, Deserialize)]
    struct CapacityRow {
        version: u8,
        free_before: usize,
        free_after: usize,
        occupants: Vec<RecordedTicket>,
        grants: Vec<RecordedTicket>,
        candidates: Vec<RecordedCandidate>,
        projects: Vec<RecordedProject>,
        counterfactual: Option<RecordedCounterfactual>,
    }

    #[derive(Debug, Deserialize)]
    struct RecordedTicket {
        ticket: String,
    }

    #[derive(Debug, Deserialize)]
    struct RecordedCandidate {
        ticket: String,
        score: String,
        exclusion: Option<String>,
        priority: u8,
    }

    #[derive(Debug, Deserialize)]
    struct RecordedProject {
        target: docket_core::slots::collision::Target,
    }

    #[derive(Debug, Deserialize)]
    struct RecordedCounterfactual {
        free_after: usize,
        grants: Vec<RecordedTicket>,
    }

    fn recorded_tickets(rows: &[RecordedTicket]) -> Vec<&str> {
        rows.iter().map(|row| row.ticket.as_str()).collect()
    }

    fn capacity_rows(home: &Path) -> Vec<CapacityRow> {
        capacity_files(home)
            .into_iter()
            .flat_map(|path| {
                std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(|line| {
                        let (_, fields) = line.split_once('\t').unwrap();
                        let (payload, _) = fields.split_once('\t').unwrap();
                        serde_json::from_str(payload).unwrap()
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    #[test]
    fn a_read_records_the_counterfactual_claim_without_changing_the_actual_grants() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        configure(&home, &[&root], "[builds]\nglobal = 2\n");
        let first = collision_ticket(&home, &root, "same.rs", "0");
        let second = collision_ticket(&home, &root, "same.rs", "1");
        let clear = collision_ticket(&home, &root, "clear.rs", "2");
        pull_roster(&home, &[]);
        assert_eq!(read(&home, &root).next, [first.as_str(), second.as_str()]);
        let rows = capacity_rows(&home);
        let [row] = rows.as_slice() else {
            panic!("expected one snapshot: {rows:?}")
        };
        assert_eq!(row.version, 2);
        assert_eq!((row.free_before, row.free_after), (2, 0));
        assert_eq!(
            recorded_tickets(&row.grants),
            [first.as_str(), second.as_str()]
        );
        assert_eq!(
            recorded_tickets(&row.counterfactual.as_ref().unwrap().grants),
            [first.as_str(), clear.as_str()]
        );
        let waiting = row.candidates.iter().find(|c| c.ticket == clear).unwrap();
        assert_eq!(waiting.score, "clear");
        assert_eq!(waiting.exclusion.as_deref(), Some("no_free_slot"));
        assert_eq!(waiting.priority, 2);
        assert_eq!(row.projects.first().unwrap().target.branch, "main");

        // Re-reading an unchanged slot decision still samples capacity. Its
        // earlier actual grants are now occupants, not new grants.
        assert_eq!(read(&home, &root).next, [first.as_str(), second.as_str()]);
        let rows = capacity_rows(&home);
        let [_, stable] = rows.as_slice() else {
            panic!("expected two snapshots: {rows:?}")
        };
        assert_eq!(stable.occupants.len(), 2);
        assert_eq!(recorded_tickets(&stable.grants), Vec::<&str>::new());
        assert_eq!(stable.free_before, 0);
    }

    #[test]
    fn a_full_capacity_evidence_day_does_not_pause_grants() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        pull_roster(&home, &[]);
        assert_eq!(read(&home, &root).next, Vec::<String>::new());
        let paths = capacity_files(&home);
        let [path] = paths.as_slice() else {
            panic!("expected one daily file: {paths:?}")
        };
        let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        let full = 128 * 1024 * 1024;
        file.set_len(full).unwrap();
        let ticket = collision_ticket(&home, &root, "clear.rs", "0");
        assert_eq!(read(&home, &root).next, [ticket]);
        assert_eq!(file.metadata().unwrap().len(), full);
    }

    #[test]
    fn an_unwritable_capacity_stream_does_not_pause_grants() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        pull_roster(&home, &[]);
        let journal = home.join(".local/share/docket");
        std::fs::create_dir_all(&journal).unwrap();
        File::create(journal.join("wait-capacity")).unwrap();
        let ticket = collision_ticket(&home, &root, "clear.rs", "0");
        assert_eq!(read(&home, &root).next, [ticket.as_str()]);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &ticket),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn overlapping_candidates_cannot_take_two_slots_from_concurrent_readers() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        configure(
            &home,
            &[&root],
            "collision_enforce = [\"docket\"]\n[builds]\nglobal = 2\n",
        );
        let a = collision_ticket(&home, &root, "shared.rs", "0");
        let b = collision_ticket(&home, &root, "shared.rs", "1");
        let c = collision_ticket(&home, &root, "other.rs", "2");
        pull_roster(&home, &[]);
        File::create(home.join("slow")).unwrap();
        let readers = [(); 2].map(|()| {
            on(&home, &root, &["capacity", "--json"])
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        });
        for reader in readers {
            let out = reader.wait_with_output().unwrap();
            assert!(out.status.success());
            let shown: Read = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(shown.next, [a.as_str(), c.as_str()]);
        }
        let grants: Vec<_> = lines(&home)
            .into_iter()
            .filter(|line| line.event == "granted")
            .map(|line| line.ticket)
            .collect();
        assert!(!grants.contains(&b));
        assert_eq!(grants, [a, c]);
        let rows = capacity_rows(&home);
        assert!(rows.iter().all(|row| row.counterfactual.is_none()));
        let first = rows.first().unwrap();
        let blocked = first.candidates.iter().find(|job| job.ticket == b).unwrap();
        assert_eq!(blocked.exclusion.as_deref(), Some("collision_blocked"));
    }

    #[test]
    fn only_one_launcher_redeems_a_grant_and_an_uncertain_launch_keeps_it() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        configure(
            &home,
            &[&root],
            "collision_enforce = [\"docket\"]\n[builds]\nglobal = 2\n",
        );
        pull_roster(&home, &[]);
        let a = collision_ticket(&home, &root, "shared.rs", "0");
        let b = collision_ticket(&home, &root, "shared.rs", "1");
        let id = grant_id(&home, &root, &a);
        let args = ["slot", "redeem", &a, "new", &id, "--json"];
        let launchers = [(); 2].map(|()| {
            on(&home, &root, &args)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        });
        let attempts = launchers.map(|child| child.wait_with_output().unwrap());
        assert_eq!(
            attempts
                .iter()
                .filter(|output| output.status.success())
                .count(),
            1
        );
        let reserved = read(&home, &root);
        assert!(reserved.next.is_empty(), "{reserved:?}");
        assert_eq!(reserved.free, Some(1));
        ok(&home, &root, &["slot", "launch-failed", &a, &id]);
        assert_eq!(read(&home, &root).next, [b]);
        assert!(!on(&home, &root, &args).output().unwrap().status.success());
    }

    #[test]
    fn rescheduling_does_not_restore_the_grant_taken_back_by_putting_aside() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "1");
        let held = read(&home, &root);
        let grant = &held.granted[0];
        assert_eq!(grant.ticket, ticket);
        reschedule_card(&root, &ticket);
        let old = grant.id.to_string();
        let err = refused(&home, &root, &["slot", "redeem", &ticket, &grant.job, &old]);
        assert!(err.contains("no matching unused grant"), "{err}");
        assert_ne!(read(&home, &root).granted[0].id, grant.id);
    }

    #[test]
    fn polling_after_rescheduling_replaces_the_unused_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "docket");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let ticket = scheduled_ticket(&home, &home, &[]);
        let held = read(&home, &home);
        let grant = &held.granted[0];
        assert_eq!(grant.ticket, ticket);
        reschedule_card(&home, &ticket);
        let after = read(&home, &home);
        assert!(after.granted.iter().all(|g| g.id != grant.id));
        assert_eq!(after.launching, []);
        let next = read(&home, &home);
        assert_eq!(next.granted[0].ticket, ticket);
        assert_ne!(next.granted[0].id, grant.id);
    }

    #[test]
    fn redeem_reads_backlog_even_without_a_capacity_poll() {
        use docket_core::column::{Actor, Event, Run};
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        configure(
            &home,
            &[&root],
            "collision_enforce = [\"docket\"]\n[builds]\nglobal = 1\n",
        );
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "1");
        let held = read(&home, &root);
        let grant = &held.granted[0];
        assert_eq!(grant.ticket, ticket);
        assert!(grant.admission.is_some());
        move_saved_card(&root, &ticket, Event::PutAside, Actor::Owner, Run::Idle);
        let id = grant.id.to_string();
        let err = refused(&home, &root, &["slot", "redeem", &ticket, &grant.job, &id]);
        assert!(err.contains("no matching unused grant"), "{err}");
        let after = read(&home, &root);
        assert_eq!(after.free, Some(1));
        assert!(after.granted.is_empty());
        assert_eq!(after.launching, []);
    }

    #[test]
    fn an_expired_enforced_grant_cannot_launch_after_its_slot_is_reassigned() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        configure(
            &home,
            &[&root],
            "collision_enforce = [\"docket\"]\n[builds]\nglobal = 1\n",
        );
        pull_roster(&home, &[]);
        let first = collision_ticket(&home, &root, "shared.rs", "1");
        let original = read(&home, &root);
        assert_eq!(tickets(&original.granted), [&first]);
        let grant = &original.granted[0];
        let pin = grant.admission.as_ref().unwrap();
        let second = collision_ticket(&home, &root, "shared.rs", "0");

        // Age the grant in the fixture instead of waiting ten minutes.
        let history = CollisionHistory::new(&home.join(".local/share/docket"));
        let mut rows = history.read().unwrap();
        for row in &mut rows {
            if row.event == HistoryEvent::Granted && row.ticket == first {
                row.at = "2000-01-01T00:00:00Z".parse().unwrap();
            }
        }
        File::create(history.path()).unwrap();
        history.append(&rows).unwrap();
        assert_eq!(read(&home, &root).next, Vec::<String>::new());
        assert!(
            lines(&home)
                .iter()
                .any(|line| line.ticket == first && line.event == "lapsed")
        );
        assert_eq!(read(&home, &root).next, [second.as_str()]);

        let id = grant.id.to_string();
        let err = refused(&home, &root, &["slot", "redeem", &first, &grant.job, &id]);
        assert!(err.contains("no matching unused grant"), "{err}");
        assert_eq!(read(&home, &root).next, [second.as_str()]);
        assert_eq!(
            grant.id, pin.id,
            "both modes expose the same grant ID field"
        );
    }

    #[test]
    fn launch_failed_refuses_edited_worktrees_even_without_an_observed_start() {
        for commit in [false, true] {
            let (dir, ticket, id) = unobserved_launch();
            let home = root_path(&dir);
            let root = home.join("repo");
            let tree = home.join("tree");
            launch_turn(&home, &ticket, "working", 42, 0, Some(&id));
            write_fixture(&tree.join("shared.rs"), "work in progress\n");
            if commit {
                git(&tree, &["add", "shared.rs"]);
                git(&tree, &["commit", "-qm", "build work"]);
            }
            herdr(&home, &[]);
            let result = on(&home, &root, &["slot", "launch-failed", &ticket, &id])
                .output()
                .unwrap();
            assert!(!result.status.success(), "committed={commit}: {result:?}");
            let stderr = std::str::from_utf8(&result.stderr).unwrap();
            assert!(stderr.contains(tree.to_str().unwrap()), "{stderr}");
            assert_eq!(read(&home, &root).free, Some(1));
        }
    }

    #[test]
    fn launch_failed_frees_a_slot_with_an_untouched_worktree() {
        let (dir, ticket, id) = unobserved_launch();
        let home = root_path(&dir);
        let root = home.join("repo");
        let rival = collision_ticket(&home, &root, "shared.rs", "1");
        ok(&home, &root, &["slot", "launch-failed", &ticket, &id]);
        assert_eq!(read(&home, &root).next, [rival]);
    }

    #[test]
    fn grant_lapse_launcher_reason_is_saved_only_on_accepted_failure() {
        let (dir, ticket, id) = unobserved_launch();
        let home = root_path(&dir);
        let root = home.join("repo");
        let history = CollisionHistory::new(&home.join(".local/share/docket"));
        let reason = "expected an unclaimed ticket";
        assert_eq!(
            saved_card(&root, &ticket).column(),
            docket_core::column::Column::Ready
        );
        ok(
            &home,
            &root,
            &["slot", "launch-failed", &ticket, &id, "--reason", reason],
        );
        refused(
            &home,
            &root,
            &[
                "slot",
                "launch-failed",
                &ticket,
                &id,
                "--reason",
                "late refusal",
            ],
        );
        let card = saved_card(&root, &ticket);
        assert_eq!(card.column(), docket_core::column::Column::Blocked);
        assert_eq!(card.public_reason(), Some(reason));
        let entries = history.read().unwrap();
        let mut failures = entries
            .iter()
            .filter(|line| line.event == HistoryEvent::LaunchFailed);
        assert_eq!(
            failures.next().unwrap().launch_failure_reason.as_deref(),
            Some(reason)
        );
        assert_eq!(failures.next(), None);
    }

    fn unobserved_launch() -> (tempfile::TempDir, String, String) {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let id = grant_id(&home, &root, &ticket);
        ok(&home, &root, &["slot", "redeem", &ticket, "new", &id]);
        git(
            &root,
            &[
                "worktree",
                "add",
                "-qb",
                &format!("feat/{ticket}-work"),
                home.join("tree").to_str().unwrap(),
                &base,
            ],
        );
        (dir, ticket, id)
    }

    #[test]
    fn an_enforced_self_build_must_redeem_and_release_preserves_its_paths() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let rival = collision_ticket(&home, &root, "shared.rs", "1");
        let id = grant_id(&home, &root, &ticket);
        for refused in [
            vec!["slot", "self", &ticket],
            vec!["slot", "redeem", &ticket, "fix_round", &id, "--self"],
        ] {
            let result = on(&home, &root, &refused).output().unwrap();
            assert!(!result.status.success(), "{result:?}");
        }
        let args = ["slot", "redeem", &ticket, "new", &id, "--self", "--json"];
        ok(&home, &root, &args);
        assert_eq!(read(&home, &root).running, Some(1));
        assert!(!on(&home, &root, &args).output().unwrap().status.success());
        ok(&home, &root, &["slot", "release", &ticket]);
        let stopped = read(&home, &root);
        assert_eq!((stopped.running, stopped.free), (Some(0), Some(2)));
        assert!(stopped.next.is_empty(), "{stopped:?}");
        assert_eq!(
            exact(&home, HistoryEvent::Collision, &rival)[0].source,
            ticket
        );
    }

    #[test]
    fn an_unmatched_turn_cannot_settle_an_uncertain_launch() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let id = grant_id(&home, &root, &ticket);
        ok(&home, &root, &["slot", "redeem", &ticket, "new", &id]);
        herdr_turn(&home, &ticket, "working", 42, 0);
        let working = read(&home, &root);
        assert_eq!(working.ungranted[0].ticket, ticket);
        assert_eq!(working.free, Some(1));
        let refused = on(&home, &root, &["slot", "launch-failed", &ticket, &id])
            .output()
            .unwrap();
        assert!(!refused.status.success(), "{refused:?}");
        launch_turn(&home, &ticket, "done", 43, 1, Some(&id));
        assert_eq!(read(&home, &root).free, Some(2));
        assert!(
            lines(&home)
                .iter()
                .any(|line| line.ticket == ticket && line.event == "started")
        );
    }

    fn enforce(home: &Path, root: &Path) {
        configure(
            home,
            &[root],
            "collision_enforce = [\"docket\"]\n[builds]\nglobal = 2\n",
        );
    }

    fn grant_id(home: &Path, root: &Path, ticket: &str) -> String {
        let shown = read(home, root);
        shown
            .granted
            .iter()
            .find(|grant| grant.ticket == ticket)
            .and_then(|grant| grant.admission.as_ref())
            .unwrap_or_else(|| panic!("missing enforced grant for {ticket}: {shown:?}"))
            .id
            .to_string()
    }

    fn collision_wait<'a>(shown: &'a Read, ticket: &str, kind: &str) -> &'a WaitReason {
        let [wait] = shown.waiting.as_slice() else {
            panic!("expected one held job: {shown:?}")
        };
        assert_eq!(
            (
                wait.ticket.as_str(),
                wait.project.as_str(),
                wait.job.as_str()
            ),
            (ticket, "docket", "new")
        );
        assert_eq!((&wait.place, &wait.ahead), (&None, &None));
        let reason = wait.held_by.as_ref().unwrap();
        assert_eq!(reason.kind, kind);
        reason
    }

    #[derive(Debug, Deserialize)]
    struct ReadyRow {
        id: String,
        pickup: String,
        why: Option<String>,
        held_by: Option<WaitReason>,
    }

    fn ready_rows(home: &Path, root: &Path, args: &[&str]) -> Vec<ReadyRow> {
        serde_json::from_slice(&ok(home, root, args)).unwrap()
    }

    fn ready_row(home: &Path, root: &Path, ticket: &str) -> ReadyRow {
        ready_rows(home, root, &["ready", "--go", "--json"])
            .into_iter()
            .find(|row| row.id == ticket)
            .expect("the ticket is in ready --go")
    }

    #[test]
    fn collision_wait_exact_overlap_names_the_unpublished_build() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, _, tree) = started_collision_build(&home, &root, &base, false);
        write_fixture(&tree.join("shared.rs"), "unpublished edits\n");
        git(&tree, &["add", "shared.rs"]);
        git(&tree, &["commit", "-qm", "unpublished work"]);
        let head = git(&tree, &["rev-parse", "HEAD"]);
        herdr_turn(&home, &ticket, "done", 42, 1);
        let waiting = collision_ticket(&home, &root, "shared.rs", "1");
        let shown = read(&home, &root);
        assert_eq!(shown.free, Some(2));
        assert_eq!(shown.next, Vec::<String>::new());
        let reason = collision_wait(&shown, &waiting, "exact_overlap");
        assert_eq!(
            reason.blockers.as_deref().unwrap(),
            [WaitBlocker {
                source: ticket.clone(),
                head: Some(head),
                paths: Some(vec!["shared.rs".to_owned()]),
            }]
        );
        assert_eq!(reason.unknown.as_deref(), Some([].as_slice()));
        assert_eq!(shown.excluded.as_ref().unwrap().held_by_collision, Some(1));
        let row = ready_row(&home, &root, &waiting);
        assert_eq!(row.pickup, "waiting_for_slot", "{row:?}");
        assert_eq!(row.held_by.as_ref(), Some(reason));
        let why = row.why.unwrap();
        assert!(why.contains(&ticket) && why.contains("shared.rs"), "{why}");
        let unclaimed = ready_rows(&home, &root, &["ready", "--go", "--unclaimed", "--json"]);
        assert!(
            unclaimed.iter().all(|row| row.id != waiting),
            "{unclaimed:?}"
        );

        // An existing journal has the verdict but not the enforcement marker.
        let history = CollisionHistory::new(&home.join(".local/share/docket"));
        let mut old_lines = history.read().unwrap();
        for line in &mut old_lines {
            line.collision_hold = None;
        }
        std::fs::remove_file(history.path()).unwrap();
        history.append(&old_lines).unwrap();
        assert!(ready_row(&home, &root, &waiting).held_by.is_none());
        assert_eq!(read(&home, &root).waiting, shown.waiting);
        assert_eq!(
            ready_row(&home, &root, &waiting).held_by.as_ref(),
            Some(reason)
        );
        assert!(
            history
                .read()
                .unwrap()
                .iter()
                .skip(old_lines.len())
                .any(|line| line.ticket == waiting
                    && line.collision_hold.is_some()
                    && line.collision.is_none())
        );
    }

    #[test]
    fn collision_wait_unknown_footprint_names_the_other_work() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        git(&root, &["switch", "-qc", "sibling"]);
        write_fixture(&root.join("shared.rs"), "sibling edits\n");
        git(&root, &["add", "shared.rs"]);
        git(&root, &["commit", "-qm", "sibling pull"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        pull_roster(&home, &[forge_pull("sibling", &head, "main", &base)]);
        let ticket = scheduled_ticket(&home, &root, &["--priority", "0"]);
        let shown = read(&home, &root);
        let reason = collision_wait(&shown, &ticket, "unknown_footprint");
        assert_eq!(reason.candidate, Some(true));
        assert_eq!(
            reason.blockers.as_deref().unwrap(),
            [WaitBlocker {
                source: PULL_URL.to_owned(),
                head: Some(head),
                paths: None,
            }]
        );
        let row = ready_row(&home, &root, &ticket);
        assert_eq!(row.pickup, "waiting_for_slot", "{row:?}");
        assert_eq!(row.held_by.as_ref(), Some(reason));
        assert_eq!(
            row.why.unwrap(),
            format!("Unknown footprint: ticket paths unknown; cannot compare with {PULL_URL}")
        );
    }

    #[test]
    fn collision_wait_unavailable_roster_does_not_claim_an_overlap() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        write_fixture(&home.join("pulls.json"), "unreadable");
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let shown = read(&home, &root);
        let reason = collision_wait(&shown, &ticket, "unavailable_roster");
        assert_eq!(reason.missing.as_deref().unwrap(), ["pull_roster"]);
        assert!(reason.blockers.is_none());
        let row = ready_row(&home, &root, &ticket);
        assert_eq!(row.pickup, "waiting_for_slot", "{row:?}");
        assert_eq!(row.held_by.as_ref(), Some(reason));
        assert_eq!(
            row.why.as_deref(),
            Some("Could not read the forge PR roster")
        );

        // The very same verdict is diagnostic only once enforcement is off.
        configure(&home, &[&root], "[builds]\nglobal = 2\n");
        herdr(&home, &[("other-1", "working"), ("other-2", "working")]);
        let advisory = read(&home, &root);
        assert_eq!(advisory.waiting[0].place, Some(1), "{advisory:?}");
        assert!(advisory.waiting[0].held_by.is_none(), "{advisory:?}");
        let row = ready_row(&home, &root, &ticket);
        assert!(row.held_by.is_none());
        assert_eq!(row.pickup, "waiting_for_slot");
    }

    #[test]
    fn collision_wait_projection_preserves_a_normal_slot_wait() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        herdr(&home, &[("other-1", "working"), ("other-2", "working")]);
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let shown = read(&home, &root);
        assert_eq!(
            shown.waiting,
            [Waiting {
                ticket: ticket.clone(),
                project: "docket".to_owned(),
                job: "new".to_owned(),
                place: Some(1),
                ahead: Some(vec![]),
                held_by: None,
            }]
        );
        assert!(shown.collision_waits.is_empty(), "{shown:?}");
        assert_eq!(shown.excluded.unwrap().held_by_collision, None);
        let row = ready_row(&home, &root, &ticket);
        assert!(row.held_by.is_none());
        assert_eq!(row.pickup, "waiting_for_slot");
    }

    #[test]
    fn exact_or_unknown_pull_blockers_yield_the_guarantee_to_clear_work() {
        for unknown in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            let root = home.join("repo");
            let base = collision_project(&home, &root);
            enforce(&home, &root);
            git(&root, &["switch", "-qc", "sibling"]);
            write_fixture(&root.join("shared.rs"), "sibling edits\n");
            git(&root, &["add", "shared.rs"]);
            git(&root, &["commit", "-qm", "sibling pull"]);
            let head = git(&root, &["rev-parse", "HEAD"]);
            git(&root, &["switch", "-q", "--detach", &base]);
            let clear = collision_ticket(&home, &root, "other.rs", "2");
            let blocked = if unknown {
                scheduled_ticket(&home, &root, &["--priority", "0"])
            } else {
                collision_ticket(&home, &root, "shared.rs", "0")
            };
            pull_roster(&home, &[forge_pull("sibling", &head, "main", &base)]);
            let shown = read(&home, &root);
            assert_eq!(shown.next, [clear]);
            assert_eq!(shown.granted[0].slot, "guaranteed");
            assert_eq!(shown.free, Some(1));
            match &shown.collision_waits[&blocked] {
                CollisionVerdict::UnknownFootprint {
                    candidate: true,
                    blockers,
                } if unknown => {
                    assert!(blockers.iter().any(|blocker| blocker.source == PULL_URL));
                }
                CollisionVerdict::ExactOverlap { blockers, .. } if !unknown => {
                    assert_eq!(blockers[0].source, PULL_URL);
                    assert_eq!(blockers[0].paths, ["shared.rs".to_owned()].into());
                }
                wrong @ (CollisionVerdict::ExactOverlap { .. }
                | CollisionVerdict::UnknownFootprint { .. }
                | CollisionVerdict::Clear
                | CollisionVerdict::UnavailableRoster { .. }) => {
                    panic!("unexpected verdict: {wrong:?}")
                }
            }
        }
    }

    #[test]
    fn changed_inputs_revoke_unused_grants_without_a_lapse() {
        for change in ["paths", "target", "roster", "pull"] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            let root = home.join("repo");
            let base = collision_project(&home, &root);
            enforce(&home, &root);
            let ticket = collision_ticket(&home, &root, "shared.rs", "0");
            pull_roster(&home, &[]);
            let id = grant_id(&home, &root, &ticket);
            match change {
                "paths" => {
                    let path = root.join("tickets").join(format!("{ticket}.md"));
                    let text = std::fs::read_to_string(&path)
                        .unwrap()
                        .replace("shared.rs", "other.rs");
                    write_fixture(&path, text);
                }
                "target" => {
                    git(&root, &["update-ref", "refs/remotes/origin/other", &base]);
                    git(
                        &root,
                        &[
                            "symbolic-ref",
                            "refs/remotes/origin/HEAD",
                            "refs/remotes/origin/other",
                        ],
                    );
                }
                "roster" => write_fixture(&home.join("pulls.json"), "unreadable"),
                "pull" => {
                    git(&root, &["switch", "-qc", "sibling"]);
                    write_fixture(&root.join("shared.rs"), "sibling edits\n");
                    git(&root, &["add", "shared.rs"]);
                    git(&root, &["commit", "-qm", "sibling pull"]);
                    let head = git(&root, &["rev-parse", "HEAD"]);
                    git(&root, &["switch", "-q", "--detach", &base]);
                    pull_roster(&home, &[forge_pull("sibling", &head, "main", &base)]);
                }
                unexpected => panic!("unknown fixture mutation: {unexpected}"),
            }
            let attempted = on(
                &home,
                &root,
                &["slot", "redeem", &ticket, "new", &id, "--json"],
            )
            .output()
            .unwrap();
            assert!(!attempted.status.success(), "{change}: {attempted:?}");
            let journal = lines(&home);
            assert!(
                journal.iter().any(|line| line.event == "revoked"),
                "{change}: {journal:?}"
            );
            assert!(
                !journal
                    .iter()
                    .any(|line| line.event == "lapsed" || line.event == "redeemed")
            );
            if matches!(change, "paths" | "target") {
                assert_ne!(grant_id(&home, &root, &ticket), id);
            } else {
                let shown = read(&home, &root);
                assert!(shown.next.is_empty(), "{shown:?}");
            }
        }
    }

    #[test]
    fn a_redeemed_slot_stops_holding_capacity_before_its_paths_handoff() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let ticket = collision_ticket(&home, &root, "shared.rs", "0");
        let rival = collision_ticket(&home, &root, "shared.rs", "1");
        pull_roster(&home, &[]);
        let id = grant_id(&home, &root, &ticket);
        ok(&home, &root, &["slot", "redeem", &ticket, "new", &id]);
        let branch = format!("feat/{ticket}-work");
        let tree = home.join("tree");
        git(
            &root,
            &[
                "worktree",
                "add",
                "-qb",
                &branch,
                tree.to_str().unwrap(),
                &base,
            ],
        );
        write_fixture(&tree.join("shared.rs"), "work in progress\n");
        launch_turn(&home, &ticket, "idle", 42, 0, Some(&id));
        assert_eq!(read(&home, &root).free, Some(1));
        launch_turn(&home, &ticket, "working", 42, 0, Some(&id));
        let working = read(&home, &root);
        assert_eq!(working.running, Some(1));
        assert!(working.ungranted.is_empty());
        launch_turn(&home, &ticket, "done", 42, 1, Some(&id));
        let stopped = read(&home, &root);
        assert_eq!(stopped.free, Some(2));
        assert!(stopped.next.is_empty(), "{stopped:?}");
        assert!(
            !on(&home, &root, &["slot", "launch-failed", &ticket, &id])
                .output()
                .unwrap()
                .status
                .success()
        );
        assert_eq!(
            exact(&home, HistoryEvent::Collision, &rival)[0].source,
            ticket
        );
        herdr(&home, &[]);
        reschedule_card(&root, &ticket);
        let retry = read(&home, &root);
        assert_eq!(retry.next, std::slice::from_ref(&ticket));
        assert_ne!(
            retry.granted[0].admission.as_ref().unwrap().id.to_string(),
            id
        );
        assert!(retry.collision_waits.contains_key(&rival), "{retry:?}");

        git(&tree, &["add", "shared.rs"]);
        git(&tree, &["commit", "-qm", "published"]);
        let head = git(&tree, &["rev-parse", "HEAD"]);
        pull_roster(&home, &[forge_pull(&branch, &head, "main", &base)]);
        herdr(&home, &[]);
        review_card(&root, &ticket);
        let published = read(&home, &root);
        assert!(published.next.is_empty(), "{published:?}");
        let blockers = exact(&home, HistoryEvent::Collision, &rival);
        assert_eq!(blockers.len(), 1);
        assert_eq!(blockers[0].source, PULL_URL);
    }

    #[test]
    fn an_owner_stop_releases_capacity_but_not_unpublished_paths() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let (ticket, _branch, tree) = started_collision_build(&home, &root, &base, false);
        write_fixture(&tree.join("shared.rs"), "work in progress\n");
        let rival = collision_ticket(&home, &root, "shared.rs", "1");
        let disjoint = collision_ticket(&home, &root, "other.rs", "2");
        stop_card(&home, &root, &ticket);
        herdr_turn(&home, &ticket, "done", 42, 1);

        let stopped = read(&home, &root);
        assert_eq!(stopped.paused, [ticket.as_str()]);
        assert_eq!(stopped.running, Some(0));
        assert_eq!(stopped.next, [disjoint]);
        assert_eq!(
            exact(&home, HistoryEvent::Collision, &rival)[0].source,
            ticket
        );
    }

    #[test]
    fn a_stopped_build_still_contributes_commits_and_dirty_paths() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        for name in ["old.rs", "deleted.rs", "unstaged.rs"] {
            write_fixture(&root.join(name), name.repeat(200));
        }
        git(&root, &["add", "old.rs", "deleted.rs", "unstaged.rs"]);
        git(&root, &["commit", "-qm", "tracked files"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let rival = collision_ticket(&home, &root, "planned.rs", "0");
        let branch = format!("feat/{rival}-rival");
        let tree = home.join("rival");
        git(
            &root,
            &["worktree", "add", "-qb", &branch, tree.to_str().unwrap()],
        );
        git(&tree, &["mv", "old.rs", "new.rs"]);
        git(&tree, &["rm", "deleted.rs"]);
        std::fs::create_dir_all(tree.join("tickets")).unwrap();
        write_fixture(&tree.join("tickets/docket-record.md"), "committed record\n");
        git(&tree, &["add", "tickets/docket-record.md"]);
        git(
            &tree,
            &["commit", "-qm", "rename, delete and update records"],
        );
        write_fixture(&tree.join("staged.rs"), "staged\n");
        git(&tree, &["add", "staged.rs"]);
        write_fixture(&tree.join("unstaged.rs"), "unstaged\n");
        write_fixture(&tree.join("untracked.rs"), "untracked\n");
        git(&root, &["switch", "-q", "--detach", &base]);
        let records = collision_ticket(&home, &root, "tickets/docket-record.md", "1");
        let candidates = [
            "old.rs",
            "new.rs",
            "deleted.rs",
            "staged.rs",
            "unstaged.rs",
            "untracked.rs",
            "planned.rs",
        ]
        .map(|path| (path, collision_ticket(&home, &root, path, "1")));
        configure(&home, &[&root], "[builds]\nglobal = 12\n");
        herdr(&home, &[(&rival, "done")]);
        review_card(&root, &rival);
        pull_roster(&home, &[]);
        let scored = read(&home, &root);
        assert_eq!(scored.granted.len(), 8);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &records),
            Some(CollisionVerdict::Clear)
        );
        for (path, id) in candidates {
            let blockers = exact(&home, HistoryEvent::Granted, &id);
            let blocker = blockers.first().unwrap();
            assert_eq!(blocker.source, rival);
            assert_eq!(blocker.paths, [path.to_owned()].into());
        }
    }

    #[test]
    fn a_new_pr_head_changes_the_observation_without_revoking_the_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        git(&root, &["switch", "-qc", "pr"]);
        write_fixture(&root.join("pull.rs"), "first head\n");
        git(&root, &["add", "pull.rs"]);
        git(&root, &["commit", "-qm", "first head"]);
        let first = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        let id = collision_ticket(&home, &root, "pull.rs", "0");
        let pin = |head: &str, target: &str| [forge_pull("pr", head, target, &base)];
        pull_roster(&home, &pin(&first, "main"));
        let scored = read(&home, &root);
        assert_eq!(
            exact(&home, HistoryEvent::Granted, &id)
                .first()
                .unwrap()
                .source,
            PULL_URL
        );
        pull_roster(
            &home,
            &pin("2222222222222222222222222222222222222222", "main"),
        );
        let newer = read(&home, &root);
        assert_eq!(tickets(&newer.granted), tickets(&scored.granted));
        assert!(matches!(
            observed_verdict(&home, HistoryEvent::Collision, &id),
            Some(CollisionVerdict::UnknownFootprint {
                candidate: false,
                ..
            })
        ));
        pull_roster(&home, &pin(&first, "release"));
        assert_eq!(
            tickets(&read(&home, &root).granted),
            tickets(&scored.granted)
        );
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &id),
            Some(CollisionVerdict::Clear)
        );
        std::fs::remove_file(home.join("pulls.json")).unwrap();
        assert_eq!(
            tickets(&read(&home, &root).granted),
            tickets(&scored.granted)
        );
        // A roster missing for less than five minutes is not a change of
        // verdict: the history keeps the last real one.
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &id),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn a_disappeared_pull_keeps_its_claim_until_the_merge_reaches_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        git(&root, &["switch", "-qc", "pr"]);
        write_fixture(&root.join("receipt.rs"), "from pull\n");
        git(&root, &["add", "receipt.rs"]);
        git(&root, &["commit", "-qm", "pull head"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        git(&root, &["merge", "--no-ff", "-qm", "land pull", &head]);
        let merge = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        let id = collision_ticket(&home, &root, "receipt.rs", "0");
        let mut pin = forge_pull("pr", &head, "main", &base);
        pull_roster(&home, std::slice::from_ref(&pin));
        let baseline = read(&home, &root);
        assert_eq!(
            exact(&home, HistoryEvent::Granted, &id)
                .first()
                .unwrap()
                .source,
            PULL_URL
        );
        pin.state = Some("MERGED");
        pin.merge_commit = Some(MergeCommit { oid: &merge });
        serde_json::to_writer(
            File::create(home.join("closed-pulls.json")).unwrap(),
            &[pin],
        )
        .unwrap();
        pull_roster(&home, &[]);
        assert_eq!(
            tickets(&read(&home, &root).granted),
            tickets(&baseline.granted)
        );
        assert!(
            observed_verdict(&home, HistoryEvent::Collision, &id).is_none(),
            "no clear observation before origin/main moves"
        );
        git(&root, &["update-ref", "refs/remotes/origin/main", &merge]);
        assert_eq!(
            tickets(&read(&home, &root).granted),
            tickets(&baseline.granted)
        );
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &id),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn unpublished_paths_and_a_pinned_pull_coexist_until_clean_handoff() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        let rival = collision_ticket(&home, &root, "pull.rs", "0");
        let branch = format!("feat/{rival}-rival");
        let tree = home.join("rival");
        git(
            &root,
            &["worktree", "add", "-qb", &branch, tree.to_str().unwrap()],
        );
        write_fixture(&tree.join("pull.rs"), "published\n");
        git(&tree, &["add", "pull.rs"]);
        git(&tree, &["commit", "-qm", "published"]);
        let head = git(&tree, &["rev-parse", "HEAD"]);
        write_fixture(&tree.join("dirty.rs"), "unpublished\n");
        let candidate = collision_ticket(&home, &root, "dirty.rs", "1");
        let mut pin = forge_pull(&branch, &head, "main", &base);
        pull_roster(&home, std::slice::from_ref(&pin));
        herdr(&home, &[(&rival, "done")]);
        review_card(&root, &rival);
        let scored = read(&home, &root);
        assert_eq!(tickets(&scored.granted), [candidate.as_str()]);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &rival),
            Some(CollisionVerdict::Clear),
            "own PR isn't a rival"
        );
        assert_eq!(
            exact(&home, HistoryEvent::Granted, &candidate)
                .first()
                .unwrap()
                .source,
            rival
        );
        std::fs::remove_file(tree.join("dirty.rs")).unwrap();
        let next = collision_ticket(&home, &root, "pull.rs", "2");
        assert_eq!(tickets(&read(&home, &root).granted).len(), 2);
        let blockers = exact(&home, HistoryEvent::Granted, &next);
        assert_eq!(blockers.len(), 1, "{blockers:?}");
        assert_eq!(blockers.first().unwrap().source, PULL_URL);
        pin.state = Some("CLOSED");
        serde_json::to_writer(
            File::create(home.join("closed-pulls.json")).unwrap(),
            &[pin],
        )
        .unwrap();
        pull_roster(&home, &[]);
        let after = read(&home, &root);
        assert_eq!(tickets(&after.granted).len(), 2);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Collision, &next),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn a_finishing_grant_uses_the_confirmed_overlap_from_before_the_ask() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        let id = collision_ticket(&home, &root, "shared.rs", "0");
        git(&root, &["switch", "-qc", "sibling"]);
        write_fixture(&root.join("shared.rs"), "the sibling pull\n");
        git(&root, &["add", "shared.rs"]);
        git(&root, &["commit", "-qm", "sibling pull"]);
        let head = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["switch", "-q", "--detach", &base]);
        pull_roster(&home, &[forge_pull("sibling", &head, "main", &base)]);
        herdr(&home, &[(&id, "done")]);
        review_card(&root, &id);
        assert!(read(&home, &root).granted.is_empty());
        assert_eq!(
            exact(&home, HistoryEvent::Collision, &id)
                .first()
                .unwrap()
                .source,
            PULL_URL
        );
        ok(&home, &root, &["slot", "ask", &id, "fix_round"]);
        assert_eq!(tickets(&read(&home, &root).granted), [id.as_str()]);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &id),
            Some(CollisionVerdict::Clear)
        );
    }

    #[test]
    fn two_inactive_overlapping_pulls_can_finish_but_only_in_turn() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        let base = collision_project(&home, &root);
        enforce(&home, &root);
        let first = collision_ticket(&home, &root, "shared.rs", "0");
        let second = collision_ticket(&home, &root, "shared.rs", "1");
        let new = collision_ticket(&home, &root, "shared.rs", "2");
        let make_pull = |ticket: &str| {
            let branch = format!("feat/{ticket}-work");
            let tree = home.join(ticket);
            git(
                &root,
                &[
                    "worktree",
                    "add",
                    "-qb",
                    &branch,
                    tree.to_str().unwrap(),
                    &base,
                ],
            );
            write_fixture(&tree.join("shared.rs"), ticket);
            git(&tree, &["add", "shared.rs"]);
            git(&tree, &["commit", "-qm", "published"]);
            let head = git(&tree, &["rev-parse", "HEAD"]);
            forge_pull(&branch, &head, "main", &base)
        };
        let a = make_pull(&first);
        let mut b = make_pull(&second);
        b.pin.number = 426;
        b.pin.url = "https://github.com/example/docket/pull/426".into();
        pull_roster(&home, &[a, b]);
        herdr(&home, &[(&first, "done"), (&second, "done")]);
        let idle = read(&home, &root);
        assert!(idle.next.is_empty(), "{idle:?}");
        ok(&home, &root, &["slot", "ask", &first, "fix_round"]);
        ok(&home, &root, &["slot", "ask", &second, "fix_round"]);
        let shown = read(&home, &root);
        assert_eq!(tickets(&shown.granted), [&first]);
        assert_eq!(shown.free, Some(1));
        assert!(shown.next.is_empty(), "{new} is not finishing work");
        assert_eq!(
            exact(&home, HistoryEvent::Collision, &second)[0].source,
            first
        );
    }

    #[test]
    fn a_finishing_ask_cannot_excuse_new_or_unknown_overlap() {
        for unknown in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            let root = home.join("repo");
            let base = collision_project(&home, &root);
            enforce(&home, &root);
            let ticket = collision_ticket(&home, &root, "original.rs", "0");
            let clean = home.join("tree");
            let branch = format!("feat/{ticket}-work");
            git(
                &root,
                &[
                    "worktree",
                    "add",
                    "-qb",
                    &branch,
                    clean.to_str().unwrap(),
                    &base,
                ],
            );
            herdr_turn(&home, &ticket, "done", 42, 1);
            git(&root, &["switch", "-qc", "sibling"]);
            write_fixture(&root.join("shared.rs"), "sibling edits\n");
            git(&root, &["add", "shared.rs"]);
            git(&root, &["commit", "-qm", "sibling pull"]);
            let head = git(&root, &["rev-parse", "HEAD"]);
            git(&root, &["switch", "-q", "--detach", &base]);
            pull_roster(&home, &[forge_pull("sibling", &head, "main", &base)]);
            review_card(&root, &ticket);
            assert!(read(&home, &root).granted.is_empty());
            if unknown {
                pull_roster(&home, &[forge_pull("sibling", "", "main", &base)]);
            } else {
                write_fixture(&clean.join("shared.rs"), "new overlap\n");
            }
            ok(&home, &root, &["slot", "ask", &ticket, "fix_round"]);
            let shown = read(&home, &root);
            assert!(shown.granted.is_empty());
            assert_eq!(shown.free, Some(2));
        }
    }

    #[test]
    fn malformed_collision_pins_do_not_change_review_pickup() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        let in_review = collision_ticket(&home, &root, "review.rs", "0");
        review_card(&root, &in_review);
        let available = collision_ticket(&home, &root, "available.rs", "1");
        pull_roster(&home, &[]);
        write_fixture(
            &home.join("pulls.json"),
            format!(
                r#"[{{"number":425,"url":"{PULL_URL}","title":"Fixture PR","headRefName":"feat/{in_review}-review","baseRefName":"main","baseRefOid":null}}]"#
            ),
        );
        let scored = read(&home, &root);
        assert_eq!(tickets(&scored.granted), [available.as_str()]);
        assert_eq!(
            observed_verdict(&home, HistoryEvent::Granted, &available),
            Some(CollisionVerdict::UnavailableRoster {
                missing: [Missing::PullRoster].into()
            })
        );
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
        let ids: Vec<String> = (0..6)
            .map(|_| scheduled_ticket(&home, &home, &[]))
            .collect();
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
            [Some(1), Some(2)]
        );
        assert!(
            shown
                .waiting
                .iter()
                .all(|w| ids.contains(&w.ticket) && !shown.next.contains(&w.ticket))
        );
        assert_eq!(
            shown.waiting[1].ahead.as_ref().unwrap()[0].ticket,
            shown.waiting[0].ticket
        );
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
        scheduled_ticket(&home, &home, &[]);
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
        scheduled_ticket(&home, &a, &[]);
        scheduled_ticket(&home, &b, &[]);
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
        let first = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, [first]);
        let file = home.join(".local/share/docket/wait-history.jsonl");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
        let before = std::fs::read(&file).unwrap();
        scheduled_ticket(&home, &home, &[]);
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
        let id = scheduled_ticket(&home, &home, &[]);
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
        scheduled_ticket(&home, &home, &[]);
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
    /// A fake Herdr with a recipient in `root` that records sends and caller IDs.
    fn coordinator_herdr(home: &Path, root: &Path) {
        let script = format!(
            r#"#!/bin/sh
case "$1" in
ls) echo '{{"terminals":[{{"address":"t42","state":"live"}}]}}' ;;
get) echo '{{"address":"t42","state":"live","cwd":"{root}","labels":{{"role":"coordinator"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"working"}}}}' ;;
send)
    printf '%s\n' "${{HC_TERMINAL_ID:-no terminal}}" >> "$HOME/senders"
    echo "$*" >> "$HOME/sends"
    echo '{{}}' ;;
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
    fn a_grant_notice_from_another_projects_read_comes_from_docket_once() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        configure(&home, &[&a, &b], "[builds]\nglobal = 3\n");
        scheduled_ticket(&home, &a, &[]);
        coordinator_herdr(&home, &a);

        let out = on(&home, &b, &["capacity", "--json"])
            .env("HC_TERMINAL_ID", "t43")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8(out.stderr).unwrap()
        );
        let sends = std::fs::read_to_string(home.join("sends")).unwrap();
        assert_eq!(
            std::fs::read_to_string(home.join("senders")).unwrap(),
            "no terminal\n",
            "[docket] must be the only sender label"
        );

        // Apple's own read sees the grant but does not send it again.
        let shown = read(&home, &a);
        let [grant] = shown.granted.as_slice() else {
            panic!("one grant expected: {shown:?}");
        };
        // TZ=UTC in `on`, so the expiry's clock time is the notice's.
        let start_by = grant.expires.get(11..16).expect("a clock time");
        let expected = format!(
            "send --json --if working t42 [docket] Slot granted: {}, build. Start it by {start_by}.\n",
            grant.ticket
        );
        assert_eq!(sends, expected);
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
        scheduled_ticket(&home, &a, &[]);
        herdr(&home, &[]);

        let shown = read(&home, &a);
        assert_eq!(shown.running, Some(0), "{shown:?}");
        assert_eq!(shown.granted.len(), 1, "{shown:?}");
        assert!(!home.join("sends").exists(), "no coordinator, no notice");
    }

    #[test]
    fn a_new_build_seen_done_uses_its_grant_without_holding_the_slot() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&id));

        // The first capacity read after launch sees only the ended turn.
        herdr(&home, &[(&id, "done")]);
        let next = scheduled_ticket(&home, &home, &[]);
        let shown = read(&home, &home);
        let events: Vec<String> = lines(&home)
            .into_iter()
            .filter(|line| line.ticket == id)
            .map(|line| line.event)
            .collect();
        assert_eq!(
            events,
            ["startable", "waiting", "granted", "started", "freed"]
        );
        assert_eq!(shown.running, Some(0));
        assert!(shown.ungranted.is_empty(), "{shown:?}");
        assert_eq!(shown.next, [next]);
    }

    #[test]
    fn normal_launch_without_a_turn_status_then_working_keeps_its_granted_start() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&id));

        herdr_with_labels(
            &home,
            [(
                HerdrLabels {
                    ticket: &id,
                    ..HerdrLabels::default()
                },
                None,
            )],
        );
        let starting = read(&home, &home);
        assert!(
            starting.granted.is_empty() && starting.ungranted.is_empty(),
            "{starting:?}"
        );
        assert_eq!(starting.running, Some(1));
        herdr(&home, &[(&id, "working")]);
        let working = read(&home, &home);
        assert_eq!(working.running, Some(1));
        assert!(working.ungranted.is_empty(), "{working:?}");
        let starts: Vec<Line> = lines(&home)
            .into_iter()
            .filter(|line| line.event == "started")
            .collect();
        let [start] = starts.as_slice() else {
            panic!("expected one logged start: {starts:?}");
        };
        assert_eq!(start.ticket, id);
        assert!(!start.ungranted);
    }

    #[test]
    fn an_idle_launch_keeps_its_grant_for_its_first_working_turn() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&id));

        herdr_turn(&home, &id, "idle", 100, 0);
        let idle = read(&home, &home);
        assert_eq!(idle.running, Some(0));
        assert_eq!(idle.free, Some(0));
        assert!(idle.granted.is_empty(), "{idle:?}");

        herdr_turn(&home, &id, "working", 100, 0);
        let working = read(&home, &home);
        assert_eq!(working.running, Some(1));
        assert!(working.ungranted.is_empty(), "{working:?}");
        let replayed = read(&home, &home);
        assert!(replayed.ungranted.is_empty(), "{replayed:?}");
        let history = lines(&home);
        assert!(history.iter().all(|line| !line.ungranted), "{history:?}");
        let starts: Vec<bool> = history
            .iter()
            .filter(|line| line.event == "started")
            .map(|line| line.continued)
            .collect();
        assert_eq!(starts, [false, true], "{history:?}");

        // Its next turn is a new job: this launch does not cover future work.
        herdr_turn(&home, &id, "done", 100, 1);
        read(&home, &home);
        herdr_turn(&home, &id, "working", 100, 1);
        let later = read(&home, &home);
        let [warning] = later.ungranted.as_slice() else {
            panic!("expected an ungranted warning for the second turn: {later:?}");
        };
        assert_eq!(warning.ticket, id);
    }

    #[test]
    fn an_idle_launch_and_a_waiting_grant_share_only_one_slot() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (apple, pear) = (home.join("a"), home.join("b"));
        project(&home, &apple, "apple");
        project(&home, &pear, "pear");
        configure(&home, &[&apple, &pear], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &apple, &[]);
        assert_eq!(read(&home, &apple).next, std::slice::from_ref(&first));
        let waiting = scheduled_ticket(&home, &pear, &[]);

        herdr_turn(&home, &first, "idle", 100, 0);
        let idle = read(&home, &pear);
        assert_eq!(idle.running, Some(0));

        herdr_turn(&home, &first, "working", 100, 0);
        let readers = [&apple, &pear].map(|root| {
            on(&home, root, &["capacity", "--json"])
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        });
        let [apple, pear]: [Read; 2] = readers.map(|reader| {
            let out = reader.wait_with_output().unwrap();
            assert!(out.status.success(), "{out:?}");
            serde_json::from_slice(&out.stdout).unwrap()
        });
        assert!(apple.slots_paused.is_none() && pear.slots_paused.is_none());
        assert_eq!(pear.running, Some(1));
        assert!(pear.ungranted.is_empty(), "{pear:?}");
        let history =
            std::fs::read_to_string(home.join(".local/share/docket/wait-history.jsonl")).unwrap();
        assert!(
            pear.granted.iter().all(|grant| grant.ticket != waiting),
            "total=1; idle read={idle:?}\nApple read={apple:?}\nPear read={pear:?}\nhistory:\n{history}"
        );
    }

    fn schedule(home: &Path, root: &Path) -> String {
        use docket_core::column::{Actor, Change, Event, Run};
        let id = create(home, root, &[]).id;
        docket_core::Repository::move_column(
            root,
            &id,
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
        id
    }

    #[derive(Deserialize)]
    struct InstructionId {
        id: String,
    }

    fn stop_card(home: &Path, root: &Path, ticket: &str) -> String {
        let stop: InstructionId = serde_json::from_slice(&ok(
            home,
            root,
            &[
                "instruction",
                "new",
                ticket,
                "--stop",
                "--round",
                "1",
                "--terminal",
                "t42",
                "--text",
                "Wait here",
                "--json",
            ],
        ))
        .unwrap();
        ok(
            home,
            root,
            &[
                "column",
                "wait",
                ticket,
                "--waits-on",
                &format!("instruction:{}", stop.id),
                "--reason",
                "Wait here",
            ],
        );
        stop.id
    }

    fn resume_card(home: &Path, root: &Path, ticket: &str, stop: &str) {
        for state in ["acting", "done"] {
            ok(
                home,
                root,
                &[
                    "instruction",
                    "stop",
                    ticket,
                    stop,
                    state,
                    "--evidence",
                    "Stopped",
                ],
            );
        }
        let resume: InstructionId = serde_json::from_slice(&ok(
            home,
            root,
            &["instruction", "resume", ticket, "--json"],
        ))
        .unwrap();
        for state in ["acting", "done"] {
            ok(
                home,
                root,
                &[
                    "instruction",
                    "outcome",
                    ticket,
                    &resume.id,
                    state,
                    "--evidence",
                    "Resumed",
                ],
            );
        }
        assert_eq!(
            saved_card(root, ticket).column(),
            docket_core::column::Column::Ready
        );
    }

    #[test]
    fn a_saved_stop_releases_an_occupied_slot_and_requeues_it_as_resume() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = schedule(&home, &home);
        assert_eq!(read(&home, &home).next, [first.as_str()]);
        ok(&home, &home, &["slot", "self", &first]);
        let next = schedule(&home, &home);
        let occupied = read(&home, &home);
        assert_eq!((occupied.running, occupied.free), (Some(1), Some(0)));
        assert!(occupied.granted.is_empty());

        let stop = stop_card(&home, &home, &first);
        let stopped = read(&home, &home);
        assert_eq!((stopped.running, stopped.free), (Some(0), Some(0)));
        assert_eq!(stopped.paused, [first.as_str()]);
        assert_eq!(stopped.next, [next.as_str()]);
        let next_id = stopped.granted[0].id;

        resume_card(&home, &home, &first, &stop);
        let resumed = read(&home, &home);
        assert_eq!(resumed.paused, Vec::<String>::new());
        assert_eq!(tickets(&resumed.granted), [next.as_str()]);
        assert_eq!(resumed.granted[0].id, next_id);
        assert_eq!(resumed.waiting[0].ticket, first);
        assert_eq!(resumed.waiting[0].job, "resume");
    }

    #[test]
    fn owner_stop_frees_the_slot_for_the_next_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, std::slice::from_ref(&first));
        let waiting = scheduled_ticket(&home, &home, &[]);

        // Before its first working turn, an idle launch still holds a slot.
        herdr_turn(&home, &first, "idle", 100, 0);
        assert_eq!(read(&home, &home).free, Some(0));
        stop_card(&home, &home, &first);

        let stopped = read(&home, &home);
        assert_eq!(stopped.next, [waiting], "{stopped:?}");
        assert_eq!(stopped.running, Some(0), "{stopped:?}");
        assert_eq!(stopped.paused, [first], "{stopped:?}");
    }

    #[test]
    fn releasing_two_owner_stops_requeues_both_without_exceeding_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");

        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &home, &["--priority", "1"]);
        assert_eq!(read(&home, &home).next, [first.as_str()]);
        herdr(&home, &[(&first, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));
        let first_stop = stop_card(&home, &home, &first);
        herdr(&home, &[(&first, "done")]);
        assert_eq!(read(&home, &home).paused, [first.as_str()]);

        let second = scheduled_ticket(&home, &home, &["--priority", "2"]);
        assert_eq!(read(&home, &home).next, [second.as_str()]);
        herdr(&home, &[(&second, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));
        let second_stop = stop_card(&home, &home, &second);
        let current = scheduled_ticket(&home, &home, &["--priority", "3"]);
        herdr(&home, &[]);
        assert_eq!(read(&home, &home).next, [current.as_str()]);
        herdr(&home, &[(&current, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));

        for (ticket, stop) in [(&second, &second_stop), (&first, &first_stop)] {
            resume_card(&home, &home, ticket, stop);
        }
        let full = read(&home, &home);
        assert_eq!(full.running, Some(1), "{full:?}");
        assert!(
            full.paused.is_empty() && full.granted.is_empty(),
            "{full:?}"
        );
        let order: Vec<_> = full
            .waiting
            .iter()
            .map(|job| (job.ticket.as_str(), job.job.as_str(), job.place))
            .collect();
        assert_eq!(
            order,
            [
                (first.as_str(), "resume", Some(1)),
                (second.as_str(), "resume", Some(2))
            ]
        );

        herdr(&home, &[(&current, "done")]);
        let room = read(&home, &home);
        assert_eq!(tickets(&room.granted), [first.as_str()], "{room:?}");
        assert_eq!(room.granted[0].job, "resume");
        assert_eq!(room.waiting[0].ticket, second);
        assert_eq!(room.free, Some(0), "{room:?}");
        assert!(
            room.next.is_empty(),
            "finishing grants are not new builds: {room:?}"
        );
    }

    #[test]
    fn an_owner_stop_requeues_a_build_that_predates_the_slot_history() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let ticket = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&ticket, "done")]);
        let stop = stop_card(&home, &home, &ticket);
        assert_eq!(read(&home, &home).paused, [ticket.as_str()]);

        resume_card(&home, &home, &ticket, &stop);
        let resumed = read(&home, &home);
        assert_eq!(tickets(&resumed.granted), [ticket.as_str()], "{resumed:?}");
        assert_eq!(resumed.granted[0].job, "resume");
    }

    #[test]
    fn an_owner_stop_releases_a_self_slot_without_a_live_build() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, [first.as_str()]);
        ok(&home, &home, &["slot", "self", &first]);
        let second = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).running, Some(1));
        stop_card(&home, &home, &first);

        let stopped = read(&home, &home);
        assert_eq!(stopped.running, Some(0), "{stopped:?}");
        assert_eq!(stopped.repo_running, Some(0), "{stopped:?}");
        assert_eq!(stopped.paused, [first]);
        assert_eq!(stopped.next, [second]);
    }

    #[test]
    fn an_owner_stop_with_a_working_terminal_cannot_free_its_slot() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, [first.as_str()]);
        herdr(&home, &[(&first, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));
        stop_card(&home, &home, &first);
        let second = scheduled_ticket(&home, &home, &[]);

        for status in ["working", "future_status"] {
            herdr(&home, &[(&first, status)]);
            let working = read(&home, &home);
            assert_eq!((working.running, working.free), (Some(1), Some(0)));
            assert_eq!(working.ids.as_deref(), Some(std::slice::from_ref(&first)));
            assert!(
                working.paused.is_empty() && working.granted.is_empty(),
                "{working:?}"
            );
            assert_eq!(working.waiting[0].ticket, second);
        }

        herdr(&home, &[(&first, "done")]);
        let stopped = read(&home, &home);
        assert_eq!((stopped.running, stopped.free), (Some(0), Some(0)));
        assert_eq!(stopped.paused, [first]);
        assert_eq!(stopped.next, [second]);
    }

    #[test]
    fn a_dependency_wait_does_not_cancel_an_idle_launch() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &home, &[]);
        assert_eq!(read(&home, &home).next, [first.as_str()]);
        let dependency = scheduled_ticket(&home, &home, &[]);
        herdr_turn(&home, &first, "idle", 100, 0);
        assert_eq!(read(&home, &home).free, Some(0));
        ok(&home, &home, &["dep", "add", &first, &dependency]);
        ok(
            &home,
            &home,
            &[
                "column",
                "wait",
                &first,
                "--reason",
                "Wait here",
                "--waits-on",
                &dependency,
            ],
        );

        let held = read(&home, &home);
        assert_eq!(held.free, Some(0));
        assert!(
            held.paused.is_empty() && held.granted.is_empty(),
            "{held:?}"
        );
        assert_eq!(held.waiting[0].ticket, dependency);
    }

    #[test]
    fn an_idle_launch_holds_its_slot_until_the_startup_observation_ends() {
        for end in [Some("done"), Some("blocked"), None] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            herdr(&home, &[]);
            let first = scheduled_ticket(&home, &home, &[]);
            assert_eq!(read(&home, &home).next, std::slice::from_ref(&first));
            let waiting = scheduled_ticket(&home, &home, &[]);

            herdr_turn(&home, &first, "idle", 100, 0);
            for _ in 0..2 {
                let idle = read(&home, &home);
                assert_eq!(idle.running, Some(0), "{idle:?}");
                assert_eq!(idle.free, Some(0), "{idle:?}");
                assert!(idle.granted.is_empty(), "{idle:?}");
            }

            match end {
                Some(status) => herdr_turn(&home, &first, status, 100, 0),
                None => herdr(&home, &[]),
            }
            let stopped = read(&home, &home);
            assert_eq!(stopped.running, Some(0), "{end:?}: {stopped:?}");
            assert_eq!(stopped.next, [waiting], "{end:?}: {stopped:?}");
            let events: Vec<String> = lines(&home)
                .into_iter()
                .filter(|line| line.ticket == first)
                .map(|line| line.event)
                .collect();
            assert_eq!(
                events,
                ["startable", "waiting", "granted", "started", "freed"]
            );
        }
    }

    #[test]
    fn issue_chat_and_scratch_labels_do_not_use_grants() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 2\n");
        let chat = scheduled_ticket(&home, &home, &[]);
        let scratch = scheduled_ticket(&home, &home, &[]);
        seed_expired_grants(&home, &[&chat, &scratch]);
        herdr_with_labels(
            &home,
            [
                (
                    HerdrLabels {
                        ticket: &chat,
                        role: Some("issue-chat"),
                        ..HerdrLabels::default()
                    },
                    Some("done"),
                ),
                (
                    HerdrLabels {
                        ticket: &scratch,
                        scratch: Some("1"),
                        ..HerdrLabels::default()
                    },
                    Some("idle"),
                ),
            ],
        );

        let shown = read(&home, &home);
        assert!(shown.granted.is_empty(), "{shown:?}");
        let history = lines(&home);
        for id in [chat, scratch] {
            let events: Vec<&str> = history
                .iter()
                .filter(|line| line.ticket == id)
                .map(|line| line.event.as_str())
                .collect();
            assert_eq!(events, ["startable", "waiting", "granted", "lapsed"]);
        }
    }

    fn seed_expired_grants(home: &Path, tickets: &[&str]) {
        let data = home.join(".local/share/docket");
        std::fs::create_dir_all(&data).unwrap();
        let mut history = File::create(data.join("wait-history.jsonl")).unwrap();
        for ticket in tickets {
            for event in ["startable", "waiting", "granted"] {
                writeln!(
                    history,
                    r#"{{"at":"2026-12-19T14:22:00Z","event":"{event}","project":"apple","ticket":"{ticket}","job":"new"}}"#
                )
                .unwrap();
            }
        }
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
        let apple = scheduled_ticket(&home, &a, &[]);
        let pear = scheduled_ticket(&home, &b, &[]);
        seed_expired_grants(&home, &[&apple]);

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

    #[test]
    fn grant_lapse_report_keeps_ticket_and_project_counts_separate() {
        #[derive(Deserialize)]
        struct Report {
            tickets: Vec<StallRow>,
            project_grant_lapses: Lapses,
            slot_waits: Vec<SlotWait>,
        }
        #[derive(Deserialize)]
        struct SlotWait {
            ticket: String,
            job: String,
        }
        #[derive(Deserialize)]
        struct StallRow {
            id: String,
            accounted: Accounted,
            grant_lapses: Lapses,
        }
        #[derive(Deserialize)]
        struct Accounted {
            kind: String,
            why: String,
        }
        #[derive(Deserialize)]
        struct Lapses {
            count: usize,
            launch_failure_reason: Option<String>,
        }
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 4\n");
        herdr(&home, &[]);
        let ticket = scheduled_ticket(&home, &home, &[]);
        let other = scheduled_ticket(&home, &home, &[]);
        let data = home.join(".local/share/docket");
        std::fs::create_dir_all(&data).unwrap();
        let mut history = File::create(data.join("wait-history.jsonl")).unwrap();
        for (id, event, reason) in [
            (
                &ticket,
                "launch_failed",
                r#", "launch_failure_reason":"expected an unclaimed ticket""#,
            ),
            (&ticket, "lapsed", ""),
            (&other, "lapsed", ""),
            (&ticket, "lapsed", ""),
        ] {
            writeln!(history, r#"{{"at":"2026-12-19T14:22:00Z","event":"{event}","project":"apple","ticket":"{id}","job":"new"{reason}}}"#).unwrap();
        }
        let report: Report =
            serde_json::from_slice(&ok(&home, &home, &["stalled", "--json"])).unwrap();
        let row = report.tickets.iter().find(|row| row.id == ticket).unwrap();
        assert_eq!(row.accounted.kind, "stalled");
        assert!(
            report
                .slot_waits
                .iter()
                .any(|wait| wait.ticket == ticket && wait.job == "new")
        );
        assert_eq!(row.accounted.why, "Grant ran out unused · 2 times");
        assert_eq!(row.grant_lapses.count, 2);
        assert_eq!(
            row.grant_lapses.launch_failure_reason.as_deref(),
            Some("expected an unclaimed ticket")
        );
        assert_eq!(report.project_grant_lapses.count, 3);
        assert_eq!(
            report.project_grant_lapses.launch_failure_reason.as_deref(),
            Some("expected an unclaimed ticket")
        );
        let other = report.tickets.iter().find(|row| row.id == other).unwrap();
        assert_eq!(other.grant_lapses.count, 1);
        assert_eq!(other.grant_lapses.launch_failure_reason, None);
    }

    #[test]
    fn a_held_grant_cannot_launch_after_its_slot_is_reassigned() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        project(&home, &root, "apple");
        configure(&home, &[&root], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let first = scheduled_ticket(&home, &root, &[]);
        let original = read(&home, &root);
        assert_eq!(tickets(&original.granted), [&first]);
        let grant = &original.granted[0];
        assert!(grant.admission.is_none());

        let second = scheduled_ticket(&home, &root, &[]);
        ok(
            &home,
            &root,
            &["column", "wait", &first, "--reason", "Wait"],
        );
        assert_eq!(read(&home, &root).next, [second.as_str()]);

        let err = refused(
            &home,
            &root,
            &["slot", "redeem", &first, &grant.job, &grant.id.to_string()],
        );
        assert!(err.contains("no matching unused grant"), "{err}");
        let after = read(&home, &root);
        assert_eq!(tickets(&after.granted), [&second]);
        assert_eq!(after.running, Some(0));
    }

    #[test]
    fn slot_notice_appends_one_grant_linked_observation() {
        #[derive(Deserialize)]
        struct Receipt {
            grant_id: usize,
            result: String,
            at: jiff::Timestamp,
        }

        #[derive(Deserialize)]
        struct JournalNotice {
            event: String,
            ticket: String,
            grant_id: usize,
            grant_notice: String,
            at: jiff::Timestamp,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        project(&home, &root, "apple");
        configure(&home, &[&root], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        scheduled_ticket(&home, &root, &[]);
        let grant = read(&home, &root).granted.remove(0);
        let path = home.join(".local/share/docket/wait-history.jsonl");
        let before = std::fs::read_to_string(&path).unwrap();

        let earliest = jiff::Timestamp::now();
        // The caller needs only the machine's data, not a checkout.
        let id = grant.id.to_string();
        let receipt: Receipt = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "notice", &id, "--result", "delivered", "--json"],
        ))
        .unwrap();
        let after = std::fs::read_to_string(&path).unwrap();
        let added = after.strip_prefix(&before).unwrap();
        assert_eq!(added.lines().count(), 1);
        let line: JournalNotice = serde_json::from_str(added).unwrap();
        assert_eq!(line.event, "collision");
        assert_eq!(line.ticket, "");
        assert_eq!(line.grant_id, grant.id);
        assert_eq!(line.grant_notice, "delivered");
        assert!(line.at >= earliest && line.at <= jiff::Timestamp::now());
        assert_eq!(receipt.grant_id, grant.id);
        assert_eq!(receipt.result, "delivered");
        assert_eq!(receipt.at, line.at);
        assert_eq!(read(&home, &root).granted[0].id, grant.id);

        ok(
            &home,
            &root,
            &["slot", "redeem", &grant.ticket, &grant.job, &id],
        );
        ok(&home, &home, &["slot", "notice", &id, "--result", "read"]);
        let state = read(&home, &root);
        assert_eq!(state.launching[0].id, grant.id);
        assert!(state.granted.is_empty());
    }

    #[test]
    fn slot_notice_refuses_unknown_grants_and_results_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        project(&home, &root, "apple");
        configure(&home, &[&root], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        scheduled_ticket(&home, &root, &[]);
        let grant = read(&home, &root).granted.remove(0);
        let path = home.join(".local/share/docket/wait-history.jsonl");
        let before = std::fs::read(&path).unwrap();

        let error = refused(
            &home,
            &home,
            &["slot", "notice", "9999", "--result", "delivered"],
        );
        assert!(error.contains("unknown grant ID 9999"), "{error}");
        let id = grant.id.to_string();
        let error = refused(
            &home,
            &home,
            &["slot", "notice", &id, "--result", "guessed"],
        );
        assert!(error.contains("unknown notice result"), "{error}");
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    const NOTICE_SINCE: &str = "2026-12-20T12:00:00Z";
    const NOTICE_UNTIL: &str = "2026-12-20T12:15:00Z";

    fn seed_notice_history(home: &Path) {
        use NoticeResult::{Delivered, Read, Refused, Uncertain};
        use docket_core::slots::JobKind;
        let line = |at: &str, event, ticket| {
            WaitLine::new(at.parse().unwrap(), event, "apple", ticket, JobKind::New)
        };
        let grant = |at, ticket, id| WaitLine {
            grant_id: Some(id),
            total: Some(2),
            ..line(at, HistoryEvent::Granted, ticket)
        };
        let notice = |at, id, result| WaitLine {
            grant_id: Some(id),
            grant_notice: Some(result),
            project: String::new(),
            ..line(at, HistoryEvent::Collision, "")
        };
        CollisionHistory::new(&home.join(".local/share/docket"))
            .append(&[
                grant("2026-12-20T11:56:00Z", "apple-1", 42),
                notice("2026-12-20T11:57:00Z", 42, Refused),
                notice(NOTICE_SINCE, 42, Delivered),
                line(NOTICE_SINCE, HistoryEvent::Waiting, "apple-2"),
                grant("2026-12-20T12:01:00Z", "apple-2", 43),
                notice("2026-12-20T12:01:00Z", 43, Delivered),
                notice("2026-12-20T12:02:00Z", 42, Read),
                WaitLine {
                    grant_id: Some(42),
                    ..line("2026-12-20T12:03:00Z", HistoryEvent::Redeemed, "apple-1")
                },
                line("2026-12-20T12:11:00Z", HistoryEvent::Lapsed, "apple-2"),
                notice(NOTICE_UNTIL, 43, Uncertain),
            ])
            .unwrap();
    }

    #[test]
    fn windowed_capacity_report_distinguishes_delivered_only_from_read_and_redeemed() {
        use NoticeResult::{Delivered, Read};
        #[derive(Deserialize)]
        struct Report {
            grant_notices: Vec<NoticeRow>,
            projects: Vec<ProjectTotal>,
            idle: IdleTotal,
        }

        #[derive(Deserialize)]
        struct IdleTotal {
            idle_secs: i64,
        }

        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct NoticeRow {
            grant_id: usize,
            project: String,
            ticket: String,
            job: String,
            granted_at: jiff::Timestamp,
            events: Vec<Observation>,
        }

        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct Observation {
            result: NoticeResult,
            at: jiff::Timestamp,
        }

        #[derive(Deserialize)]
        struct ProjectTotal {
            project: String,
            slot_wait: Count,
        }

        #[derive(Deserialize)]
        struct Count {
            count: usize,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        seed_notice_history(&home);
        let report: Report = serde_json::from_slice(&ok(
            &home,
            &home,
            &[
                "capacity",
                "report",
                "--since",
                NOTICE_SINCE,
                "--until",
                NOTICE_UNTIL,
                "--by-project",
                "--json",
            ],
        ))
        .unwrap();
        let observation = |at: &str, result| Observation {
            at: at.parse().unwrap(),
            result,
        };
        assert_eq!(
            report.grant_notices,
            [
                NoticeRow {
                    grant_id: 42,
                    project: "apple".to_owned(),
                    ticket: "apple-1".to_owned(),
                    job: "new".to_owned(),
                    granted_at: "2026-12-20T11:56:00Z".parse().unwrap(),
                    events: vec![
                        observation(NOTICE_SINCE, Delivered),
                        observation("2026-12-20T12:02:00Z", Read),
                    ],
                },
                NoticeRow {
                    grant_id: 43,
                    project: "apple".to_owned(),
                    ticket: "apple-2".to_owned(),
                    job: "new".to_owned(),
                    granted_at: "2026-12-20T12:01:00Z".parse().unwrap(),
                    events: vec![observation("2026-12-20T12:01:00Z", Delivered)],
                },
            ]
        );
        assert_eq!(report.projects.len(), 1);
        assert_eq!(report.projects[0].project, "apple");
        assert_eq!(report.projects[0].slot_wait.count, 1);
        assert_eq!(report.idle.idle_secs, 60);
    }

    fn saved_card(root: &Path, ticket: &str) -> docket_core::column::Move {
        let text =
            std::fs::read_to_string(root.join(format!("tickets/{ticket}.column.json"))).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn move_saved_card(
        root: &Path,
        id: &str,
        cause: docket_core::column::Event,
        actor: docket_core::column::Actor,
        run: docket_core::column::Run,
    ) {
        docket_core::Repository::move_column(
            root,
            id,
            Some(&saved_card(root, id)),
            docket_core::column::Change {
                cause,
                actor,
                run,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
    }

    fn review_card(root: &Path, id: &str) {
        use docket_core::column::{Actor, Column, Event, Run};
        assert_eq!(saved_card(root, id).column(), Column::Ready);
        move_saved_card(root, id, Event::PickUp, Actor::Coordinator, Run::Running);
        assert_eq!(saved_card(root, id).column(), Column::InProgress);
        move_saved_card(root, id, Event::HandOff, Actor::Worker, Run::HandedOff);
        assert_eq!(saved_card(root, id).column(), Column::Review);
    }

    fn reschedule_card(root: &Path, id: &str) {
        use docket_core::column::{Actor, Column, Event, Run};
        move_saved_card(root, id, Event::PutAside, Actor::Owner, Run::Idle);
        assert_eq!(saved_card(root, id).column(), Column::Backlog);
        move_saved_card(root, id, Event::Schedule, Actor::Owner, Run::Idle);
        assert_eq!(saved_card(root, id).column(), Column::Ready);
    }

    fn schedule_card(root: &Path, id: &str) -> docket_core::column::Move {
        use docket_core::{
            Repository,
            column::{Actor, Change, Event, Run},
        };
        Repository::move_column(
            root,
            id,
            None,
            Change {
                cause: Event::Schedule,
                actor: Actor::Owner,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
        saved_card(root, id)
    }

    #[test]
    fn a_plain_redeemed_slot_survives_replay_until_returned_or_started() {
        #[derive(Deserialize)]
        struct Receipt {
            state: String,
            launch: Launched,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        project(&home, &root, "apple");
        configure(&home, &[&root], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let ticket = create(&home, &root, &[]).id;
        let scheduled = schedule_card(&root, &ticket);
        let first = read(&home, &root).granted.remove(0);
        let id = first.id.to_string();
        let redeem = ["slot", "redeem", &ticket, &first.job, &id, "--json"];
        let receipt: Receipt = serde_json::from_slice(&ok(&home, &root, &redeem)).unwrap();
        assert_eq!(receipt.state, "launching");
        assert_eq!(
            receipt.launch,
            Launched {
                ticket: ticket.clone(),
                id: first.id,
                admission: None
            }
        );
        let in_flight = read(&home, &root);
        assert_eq!(in_flight.launching, [receipt.launch]);
        assert_eq!(in_flight.free, Some(0));
        assert!(in_flight.granted.is_empty());
        assert!(refused(&home, &root, &redeem).contains("no matching unused grant"));
        assert_eq!(saved_card(&root, &ticket), scheduled);

        ok(&home, &root, &["slot", "launch-failed", &ticket, &id]);
        let replacement = read(&home, &root);
        assert_eq!(saved_card(&root, &ticket), scheduled);
        assert_eq!(replacement.launching, []);
        let next = &replacement.granted[0];
        assert_ne!(next.id, first.id);
        assert!(refused(&home, &root, &redeem).contains("no matching unused grant"));
        let next_id = next.id.to_string();
        ok(
            &home,
            &root,
            &["slot", "redeem", &ticket, &next.job, &next_id],
        );
        launch_turn(&home, &ticket, "working", 42, 1, Some(&next_id));
        let running = read(&home, &root);
        assert_eq!(running.running, Some(1));
        assert_eq!(running.free, Some(0));
        assert_eq!(running.launching, []);
        assert!(running.ungranted.is_empty());
        let picked_up = saved_card(&root, &ticket);
        assert_eq!(picked_up.column(), docket_core::column::Column::InProgress);
        assert!(
            refused(&home, &root, &["slot", "launch-failed", &ticket, &next_id])
                .contains("no matching launch")
        );
        assert_eq!(saved_card(&root, &ticket), picked_up);
    }

    // Counting everything (docket-nwi.13): finishing asks, design rounds,
    // `--self` builds, ungranted turns and slot waits in `stalled`.

    /// `args` fails with exit 2; returns its stderr.
    fn refused(home: &Path, root: &Path, args: &[&str]) -> String {
        let out = on(home, root, args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        String::from_utf8(out.stderr).unwrap()
    }

    /// `ready --go --json` pickup for `id`.
    fn pickup(home: &Path, root: &Path, id: &str) -> String {
        ready_row(home, root, id).pickup
    }

    #[test]
    fn a_ticket_carried_by_a_records_pull_is_grantable() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let base = collision_project(&home, &home);
        let id = scheduled_ticket(&home, &home, &[]);
        let record = format!("tickets/{id}.md");
        pull_roster(
            &home,
            &[ForgePull {
                changed_files: Some(1),
                files: Some(vec![ForgeFile {
                    path: &record,
                    change_type: "MODIFIED",
                }]),
                ..forge_pull("chore/publish-records", &base, "main", &base)
            }],
        );

        assert_eq!(pickup(&home, &home, &id), "unclaimed");
        assert_eq!(tickets(&read(&home, &home).granted), [id.as_str()]);
    }

    #[test]
    fn a_build_pull_reviews_only_its_named_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let base = collision_project(&home, &home);
        let own = scheduled_ticket(&home, &home, &[]);
        let carried = scheduled_ticket(&home, &home, &[]);
        let record = format!("tickets/{carried}.md");
        for (branch, body) in [
            (format!("feat/{own}-index"), String::new()),
            ("feat/index".to_owned(), format!("Tickets: {own}")),
        ] {
            pull_roster(
                &home,
                &[ForgePull {
                    body,
                    changed_files: Some(2),
                    files: Some(vec![
                        ForgeFile {
                            path: "src/index.rs",
                            change_type: "MODIFIED",
                        },
                        ForgeFile {
                            path: &record,
                            change_type: "MODIFIED",
                        },
                    ]),
                    ..forge_pull(&branch, &base, "main", &base)
                }],
            );

            assert_eq!(pickup(&home, &home, &own), "in_review", "{branch}");
            assert_eq!(pickup(&home, &home, &carried), "unclaimed", "{branch}");
        }
    }

    /// `slot ask --json`.
    #[derive(Debug, Deserialize)]
    struct Asked {
        state: String,
        job: String,
    }

    #[test]
    fn a_fix_round_ask_with_no_build_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 4\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        let error = refused(&home, &home, &["slot", "ask", &id, "fix_round"]);
        assert!(
            error.contains(&format!(
                "No build exists for {id}; it starts as new work when granted."
            )),
            "{error}"
        );
        assert!(lines(&home).iter().all(|line| line.job != "fix_round"));
        let wrong = refused(&home, &home, &["slot", "ask", &id, "new"]);
        assert!(
            wrong.contains("fix_round, resume, step_up or after_pick"),
            "{wrong}"
        );
    }

    #[test]
    fn withdraw_removes_a_waiting_fix_round() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        let busy = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done"), (&busy, "working")]);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        let waiting = read(&home, &home).waiting;
        assert_eq!(waiting.len(), 1);
        assert_eq!(
            (waiting[0].ticket.as_str(), waiting[0].job.as_str()),
            (fix.as_str(), "fix_round")
        );

        ok(&home, &home, &["slot", "withdraw", &fix, "fix_round"]);
        herdr(&home, &[(&fix, "done"), (&busy, "done")]);
        let shown = read(&home, &home);
        assert!(shown.waiting.is_empty(), "{shown:?}");
        assert!(shown.granted.is_empty(), "{shown:?}");
    }

    #[test]
    fn withdraw_returns_an_unused_grant_to_the_next_job() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        let next = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done")]);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        let before = read(&home, &home);
        assert_eq!(tickets(&before.granted), [&fix]);
        let old = before.granted[0].id.to_string();
        assert_eq!(before.waiting[0].ticket, next);

        let withdrawn: Asked = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "withdraw", &fix, "fix_round", "--json"],
        ))
        .unwrap();
        assert_eq!(
            (withdrawn.state.as_str(), withdrawn.job.as_str()),
            ("withdrawn", "fix_round")
        );
        assert!(
            lines(&home)
                .iter()
                .any(|line| line.ticket == next && line.event == "granted")
        );
        let error = refused(&home, &home, &["slot", "redeem", &fix, "fix_round", &old]);
        assert!(error.contains("no matching unused grant"), "{error}");
        assert_eq!(tickets(&read(&home, &home).granted), [&next]);
    }

    #[test]
    fn withdraw_refuses_a_redeemed_fix_round() {
        for as_self in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            let fix = scheduled_ticket(&home, &home, &[]);
            herdr_turn(&home, &fix, "done", 42, 1);
            ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
            let id = read(&home, &home).granted[0].id.to_string();
            let mut redeem = vec!["slot", "redeem", &fix, "fix_round", &id];
            if as_self {
                redeem.push("--self");
            }
            ok(&home, &home, &redeem);
            let error = refused(&home, &home, &["slot", "withdraw", &fix, "fix_round"]);
            assert!(
                error.contains("launch-failed") && error.contains("slot release"),
                "{error}"
            );
            assert_eq!(read(&home, &home).free, Some(0));
        }
    }

    #[test]
    fn withdraw_refuses_without_a_matching_ask() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done")]);
        for job in ["fix_round", "resume"] {
            if job == "resume" {
                ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
            }
            let before = lines(&home).len();
            let error = refused(&home, &home, &["slot", "withdraw", &fix, job]);
            assert!(error.contains("no matching finishing slot ask"), "{error}");
            let out = on(&home, &home, &["slot", "withdraw", &fix, job, "--json"])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2));
            assert_eq!(out.stderr, error.as_bytes());
            let reply: std::collections::BTreeMap<String, String> =
                serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(reply["code"], "no_matching_ask");
            assert!(reply["message"].contains(&fix));
            assert_eq!(lines(&home).len(), before);
        }
        assert_eq!(tickets(&read(&home, &home).granted), [&fix]);
    }

    #[test]
    fn withdraw_replays_once_across_processes() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done")]);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        let withdraw = ["slot", "withdraw", &fix, "fix_round"];
        ok(&home, &home, &withdraw);

        let shown = read(&home, &home);
        assert!(
            shown.granted.is_empty() && shown.waiting.is_empty(),
            "{shown:?}"
        );
        refused(&home, &home, &withdraw);
        let history = CollisionHistory::new(&home.join(".local/share/docket"));
        assert_eq!(
            history
                .read()
                .unwrap()
                .iter()
                .filter(|line| line.withdrawn && line.ticket == fix)
                .count(),
            1
        );

        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        assert_eq!(tickets(&read(&home, &home).granted), [&fix]);
    }

    #[test]
    fn withdraw_takes_back_an_ask_while_the_ticket_is_held() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done")]);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        ok(&home, &home, &["column", "wait", &fix, "--reason", "Wait"]);
        ok(&home, &home, &["slot", "withdraw", &fix, "fix_round"]);
        ok(&home, &home, &["column", "clear", &fix]);
        let shown = read(&home, &home);
        assert!(
            shown.granted.is_empty() && shown.waiting.is_empty(),
            "{shown:?}"
        );
    }

    /// The pack's flow "A stall frees the slot; the resume ranks as
    /// finishing", with a fix round: it goes before a new start, waits in the
    /// finishing tier, and counts once sent into its live terminal.
    #[test]
    fn an_asked_fix_round_goes_first_and_counts_in_its_live_terminal() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        let new = scheduled_ticket(&home, &home, &[]);
        // The fix round's build ended: its terminal is idle.
        herdr(&home, &[(&fix, "done")]);
        let asked: Asked = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "ask", &fix, "fix_round", "--json"],
        ))
        .unwrap();
        assert_eq!(
            (asked.state.as_str(), asked.job.as_str()),
            ("granted", "fix_round")
        );
        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [fix.as_str()]);
        assert_eq!(shown.granted[0].job, "fix_round");
        assert_eq!(shown.waiting[0].ticket, new);
        assert_eq!(shown.free, Some(0));
        assert_eq!(pickup(&home, &home, &fix), "granted");
        assert_eq!(pickup(&home, &home, &new), "waiting_for_slot");
        let again = refused(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        assert!(again.contains("already has a slot granted"), "{again}");

        // The coordinator sends the round into the idle terminal.
        herdr(&home, &[(&fix, "working")]);
        let running = read(&home, &home);
        assert_eq!(running.running, Some(1));
        assert!(running.ungranted.is_empty(), "{running:?}");
        let started = lines(&home)
            .into_iter()
            .find(|line| line.event == "started" && line.ticket == fix)
            .unwrap();
        assert_eq!(
            (started.job.as_str(), started.ungranted),
            ("fix_round", false)
        );
    }

    type DispatchFields = std::collections::BTreeMap<String, Option<serde::de::IgnoredAny>>;

    fn check_dispatch_fields(
        contract: &docket_core::consumer_contract::Contract,
        path: &str,
        row: &DispatchFields,
    ) -> Result<(), String> {
        let fields = contract
            .launcher_fields
            .get(path)
            .ok_or_else(|| format!("launcher contract does not list {path}"))?;
        for key in fields {
            if !row.contains_key(key) {
                return Err(format!("{path} no longer reports {key}"));
            }
        }
        Ok(())
    }

    #[test]
    fn capacity_and_slot_ask_keep_the_fields_dispatch_reads() {
        #[derive(Deserialize)]
        struct Capacity {
            waiting: Vec<DispatchFields>,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&fix, "done")]);
        let asked: DispatchFields = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "ask", &fix, "fix_round", "--json"],
        ))
        .unwrap();
        scheduled_ticket(&home, &home, &[]);
        let capacity: Capacity =
            serde_json::from_slice(&ok(&home, &home, &["capacity", "--json"])).unwrap();
        let contract: docket_core::consumer_contract::Contract =
            serde_json::from_slice(&ok(&home, &home, &["contract", "--json"])).unwrap();
        let waiting = capacity.waiting.first().unwrap();
        for (path, row) in [("slot ask", &asked), ("capacity.waiting[]", waiting)] {
            assert_eq!(check_dispatch_fields(&contract, path, row), Ok(()));
        }

        let mut missing_job = waiting.clone();
        missing_job.remove("job");
        assert_eq!(
            check_dispatch_fields(&contract, "capacity.waiting[]", &missing_job),
            Err("capacity.waiting[] no longer reports job".into())
        );
    }

    #[test]
    fn enforced_capacity_and_redeem_keep_the_v3_wire_fields() {
        #[derive(Deserialize)]
        struct WithAdmission {
            admission: DispatchFields,
            #[serde(flatten)]
            fields: DispatchFields,
        }
        impl WithAdmission {
            fn split(mut self) -> (DispatchFields, DispatchFields) {
                self.fields
                    .insert("admission".into(), Some(serde::de::IgnoredAny));
                (self.fields, self.admission)
            }
        }
        #[derive(Deserialize)]
        struct Grants {
            granted: Vec<WithAdmission>,
        }
        #[derive(Deserialize)]
        struct Launches {
            launching: Vec<WithAdmission>,
        }
        #[derive(Deserialize)]
        struct Redeemed {
            launch: WithAdmission,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let root = home.join("repo");
        collision_project(&home, &root);
        enforce(&home, &root);
        pull_roster(&home, &[]);
        let regular = collision_ticket(&home, &root, "shared.rs", "0");
        let self_start = collision_ticket(&home, &root, "other.rs", "0");
        let json = |args: &[&str]| ok(&home, &root, args);
        // The launcher-only rows are no longer in the current inventory. The CLI still emits them.
        let contract = serde_json::from_str(include_str!(
            "../../docket-core/tests/fixtures/consumer-contract/3.json"
        ))
        .unwrap();
        let grants: Grants = serde_json::from_slice(&json(&["capacity", "--json"])).unwrap();
        let (grant, grant_pin) = grants.granted.into_iter().next().unwrap().split();
        let regular_id = grant_id(&home, &root, &regular);
        let self_id = grant_id(&home, &root, &self_start);
        let redeemed = json(&["slot", "redeem", &regular, "new", &regular_id, "--json"]);
        let (launch, launch_pin) = serde_json::from_slice::<Redeemed>(&redeemed)
            .unwrap()
            .launch
            .split();
        let capacity = json(&["capacity", "--json"]);
        let launches: Launches = serde_json::from_slice(&capacity).unwrap();
        let (launching, launching_pin) = launches.launching.into_iter().next().unwrap().split();
        let redeemed_self = json(&[
            "slot",
            "redeem",
            &self_start,
            "new",
            &self_id,
            "--self",
            "--json",
        ]);
        let (redeemed_self, self_pin) = serde_json::from_slice::<WithAdmission>(&redeemed_self)
            .unwrap()
            .split();
        for (path, row) in [
            ("capacity", serde_json::from_slice(&capacity).unwrap()),
            ("capacity.granted[]", grant),
            ("capacity.granted[].admission", grant_pin),
            ("capacity.launching[]", launching),
            ("capacity.launching[].admission", launching_pin),
            ("slot redeem", serde_json::from_slice(&redeemed).unwrap()),
            ("slot redeem.launch", launch),
            ("slot redeem.launch.admission", launch_pin),
            ("slot redeem --self", redeemed_self),
            ("slot redeem --self.admission", self_pin),
        ] {
            assert_eq!(check_dispatch_fields(&contract, path, &row), Ok(()));
        }
    }

    #[test]
    fn a_fix_round_ended_between_reads_uses_its_grant() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        review_card(&home, &fix);
        herdr_turn(&home, &fix, "done", 100, 7);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);
        assert_eq!(tickets(&read(&home, &home).granted), [fix.as_str()]);
        let next = scheduled_ticket(&home, &home, &[]);

        // Advance the grant's age without replacing the evidence the CLI saved.
        let history = docket_core::slots::history::History::new(&home.join(".local/share/docket"));
        let mut saved = history.read().unwrap();
        for line in &mut saved {
            line.at = jiff::Timestamp::MIN;
        }
        std::fs::remove_file(history.path()).unwrap();
        history.append(&saved).unwrap();

        // Herdr counted the intervening working turn; Docket never saw it working.
        herdr_turn(&home, &fix, "done", 100, 8);
        let shown = read(&home, &home);
        let history = lines(&home);
        let events: Vec<_> = history
            .iter()
            .filter(|line| line.ticket == fix)
            .map(|line| (line.event.as_str(), line.job.as_str(), line.ungranted))
            .collect();
        assert_eq!(
            events,
            [
                ("startable", "fix_round", false),
                ("waiting", "fix_round", false),
                ("granted", "fix_round", false),
                ("started", "fix_round", false),
                ("freed", "fix_round", false),
            ]
        );
        assert_eq!(shown.running, Some(0));
        assert_eq!(shown.next, [next]);
    }

    /// docket-nwi.56: a redundant ask names the grant, its job and expiry.
    #[test]
    fn asking_again_for_a_live_grant_names_its_job_and_expiry() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let id = scheduled_ticket(&home, &home, &[]);
        herdr_turn(&home, &id, "done", 100, 7);
        ok(&home, &home, &["slot", "ask", &id, "after_pick"]);
        let grant = &read(&home, &home).granted[0];
        let expires = &grant.expires;
        let again = refused(&home, &home, &["slot", "ask", &id, "after_pick"]);
        assert!(
            again.contains(&format!(
                "{id} already has a slot granted for build after the pick. Start it by {expires}."
            )),
            "{again}"
        );
    }

    /// docket-nwi.56: an ask that already waits says it is queued.
    #[test]
    fn asking_again_while_waiting_says_the_ask_is_queued() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let held = scheduled_ticket(&home, &home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&held, "done"), (&id, "done")]);
        ok(&home, &home, &["slot", "ask", &held, "after_pick"]);
        ok(&home, &home, &["slot", "ask", &id, "after_pick"]);
        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [held.as_str()], "{shown:?}");
        assert_eq!(shown.waiting[0].ticket, id, "{shown:?}");
        let again = refused(&home, &home, &["slot", "ask", &id, "after_pick"]);
        assert!(
            again.contains(&format!(
                "{id} already waits for a slot for build after the pick; place 1 in line."
            )),
            "{again}"
        );
    }

    #[test]
    fn a_reused_terminal_address_does_not_prove_a_fix_round_ran() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let fix = scheduled_ticket(&home, &home, &[]);
        herdr_turn(&home, &fix, "done", 100, 7);
        ok(&home, &home, &["slot", "ask", &fix, "fix_round"]);

        herdr_turn(&home, &fix, "done", 200, 8);
        assert_eq!(tickets(&read(&home, &home).granted), [fix.as_str()]);
        let history = lines(&home);
        assert_eq!(history.last().unwrap().event, "granted", "{history:?}");
    }

    #[test]
    fn a_build_report_lets_a_build_older_than_the_history_be_asked_for() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 2\n");
        coordinator_herdr(&home, &home);
        let id = scheduled_ticket(&home, &home, &[]);
        let folder = home.join("builds").join(&id);
        std::fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("report.md")).unwrap();
        assert_eq!(
            read(&home, &home).granted[0].job,
            "new",
            "it waits as a new start first"
        );
        let asked: Asked =
            serde_json::from_slice(&ok(&home, &home, &["slot", "ask", &id, "resume", "--json"]))
                .unwrap();
        assert_eq!(
            (asked.state.as_str(), asked.job.as_str()),
            ("granted", "resume")
        );
        let after = read(&home, &home);
        let [grant] = after.granted.as_slice() else {
            panic!("one grant expected: {after:?}");
        };
        let start_by = grant.expires.get(11..16).expect("a clock time");
        let sends = std::fs::read_to_string(home.join("sends")).unwrap();
        assert_eq!(sends.lines().count(), 2, "one notice per grant: {sends}");
        assert!(
            sends.ends_with(&format!(
                "send --json --if working t42 [docket] Slot granted: {id}, resume. Start it by {start_by}.\n"
            )),
            "{sends}"
        );
        let events: Vec<(String, String)> = lines(&home)
            .into_iter()
            .filter(|line| line.ticket == id)
            .map(|line| {
                if line.event == "granted" {
                    assert_eq!(line.total, Some(2), "{line:?}");
                }
                (line.event, line.job)
            })
            .collect();
        let pairs: Vec<(&str, &str)> = events
            .iter()
            .map(|(e, j)| (e.as_str(), j.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("startable", "new"),
                ("waiting", "new"),
                ("granted", "new"),
                ("left", "new"),
                ("startable", "resume"),
                ("waiting", "resume"),
                ("granted", "resume"),
            ]
        );
    }

    #[test]
    fn a_self_build_takes_its_grant_holds_its_slot_and_releases_it() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        scheduled_ticket(&home, &home, &[]);
        scheduled_ticket(&home, &home, &[]);
        let shown = read(&home, &home);
        let me = shown.granted[0].ticket.clone();
        let other = shown.waiting[0].ticket.clone();
        let error = refused(&home, &home, &["slot", "self", &other]);
        assert!(
            error.contains(&format!("No slot is granted for {other}")),
            "{error}"
        );
        ok(&home, &home, &["slot", "self", &me]);
        let held = read(&home, &home);
        assert_eq!(held.running, Some(1), "{held:?}");
        assert_eq!(held.ids.as_deref(), Some(std::slice::from_ref(&me)));
        assert!(held.granted.is_empty(), "{held:?}");
        assert_eq!(pickup(&home, &home, &me), "building");
        let started = lines(&home)
            .into_iter()
            .find(|line| line.event == "started" && line.ticket == me)
            .unwrap();
        assert_eq!((started.job.as_str(), started.ungranted), ("self", false));
        ok(&home, &home, &["slot", "release", &me]);
        let after = read(&home, &home);
        assert_eq!(tickets(&after.granted), [other.as_str()]);
        assert_eq!(after.running, Some(0));
        let twice = refused(&home, &home, &["slot", "release", &me]);
        assert!(twice.contains("holds no --self build slot"), "{twice}");
    }

    #[test]
    fn a_released_self_slot_is_free_after_its_terminal_closes() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let ticket = scheduled_ticket(&home, &home, &[]);
        read(&home, &home);
        ok(&home, &home, &["slot", "self", &ticket]);

        herdr(&home, &[(&ticket, "working")]);
        ok(&home, &home, &["slot", "release", &ticket]);
        let working = read(&home, &home);
        assert_eq!(
            (working.running, working.free),
            (Some(1), Some(0)),
            "{working:?}"
        );
        assert_eq!(working.ungranted.len(), 1, "{working:?}");
        assert_eq!(working.ungranted[0].ticket, ticket);

        herdr(&home, &[]);
        let closed = read(&home, &home);
        assert_eq!(
            (closed.running, closed.free),
            (Some(0), Some(1)),
            "{closed:?}"
        );
        assert!(closed.ungranted.is_empty(), "{closed:?}");
    }

    fn install_ordered_self_fix_readers(home: &Path, fix: &str) {
        // Apple reaches the snapshot with the lock before Pear finishes reading
        // repository facts. Neither can append before both reads have begun.
        let wait = r#"wait_for() {
    left=500
    while [ ! -f "$1" ] && [ "$left" -gt 0 ]; do
        sleep 0.01
        left=$((left - 1))
    done
    [ -f "$1" ] || exit 97
}"#;
        let hc_path = home.join("bin/hc");
        let original_hc = std::fs::read_to_string(&hc_path).unwrap();
        let (_, hc_body) = original_hc.split_once('\n').unwrap();
        let hc = format!(
            r#"#!/bin/sh
{wait}
case "$SLOT_TEST_READER:$1" in
    apple:ls)
        touch "$HOME/apple-snapshot"
        wait_for "$HOME/pear-facts" ;;
    pear:ls)
        cp "$HOME/.local/share/docket/wait-history.jsonl" "$HOME/before-pear-rank.jsonl" ;;
esac
{hc_body}"#
        );
        crate::executable::install(&hc_path, &hc, 0o700);
        let gh = format!(
            r#"#!/bin/sh
{wait}
if [ "$SLOT_TEST_READER" = pear ]; then
    wait_for "$HOME/apple-snapshot"
    touch "$HOME/pear-facts"
fi
echo '[{{"number":1,"url":"https://github.com/test/apple/pull/1","headRefName":"feat/{fix}-fix","title":"Fix {fix}"}}]'
"#
        );
        crate::executable::install(&home.join("bin/gh"), &gh, 0o700);
    }

    #[test]
    fn a_self_fix_holds_its_slot_while_the_original_pull_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        let (a, b) = (home.join("a"), home.join("b"));
        project(&home, &a, "apple");
        project(&home, &b, "pear");
        configure(&home, &[&a, &b], "[builds]\nglobal = 1\n");
        coordinator_herdr(&home, &a);
        let fix = scheduled_ticket(&home, &a, &[]);
        let folder = a.join("builds").join(&fix);
        std::fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("report.md")).unwrap();
        assert!(
            Command::new("git")
                .current_dir(&a)
                .args([
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/test/apple.git",
                ])
                .status()
                .unwrap()
                .success()
        );
        install_ordered_self_fix_readers(&home, &fix);
        assert_eq!(pickup(&home, &a, &fix), "in_review");
        let waiting = scheduled_ticket(&home, &b, &[]);
        let asked: Asked = serde_json::from_slice(&ok(
            &home,
            &a,
            &["slot", "ask", &fix, "fix_round", "--json"],
        ))
        .unwrap();
        assert_eq!(
            (asked.state.as_str(), asked.job.as_str()),
            ("granted", "fix_round")
        );
        let started = String::from_utf8(ok(&home, &a, &["slot", "self", &fix, "--json"])).unwrap();
        assert_eq!(
            serde_json::from_str::<Asked>(&started).unwrap().state,
            "running"
        );
        let readers = [(&a, "apple"), (&b, "pear")].map(|(root, reader)| {
            on(&home, root, &["capacity", "--json"])
                .env("SLOT_TEST_READER", reader)
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        });
        let [apple, pear]: [Read; 2] = readers.map(|reader| {
            let out = reader.wait_with_output().unwrap();
            assert!(out.status.success(), "{out:?}");
            serde_json::from_slice(&out.stdout).unwrap()
        });
        assert!(home.join("apple-snapshot").is_file() && home.join("pear-facts").is_file());
        assert!(apple.slots_paused.is_none() && pear.slots_paused.is_none());
        assert!(apple.ungranted.is_empty() && pear.ungranted.is_empty());
        let before_pear = std::fs::read_to_string(home.join("before-pear-rank.jsonl")).unwrap();
        assert!(
            pear.granted.iter().all(|grant| grant.ticket != waiting),
            "{fix} still works in the coordinator (no new report or release), but {waiting} was granted: 1+1>1\n\
             self start: {started}\nApple read first: {apple:?}\nPear read second: {pear:?}\n\
             History at Pear's snapshot, before it ranks:\n{before_pear}"
        );
        assert_eq!((apple.running, pear.running), (Some(1), Some(1)));

        File::create(folder.join("report.md"))
            .unwrap()
            .write_all(b"Edit to the original report")
            .unwrap();
        assert_eq!(read(&home, &b).running, Some(1));
        File::create(folder.join("report-r2.md")).unwrap();
        let complete = read(&home, &b);
        assert_eq!(complete.running, Some(0));
        assert_eq!(complete.granted[0].ticket, waiting);
    }

    fn go_design(home: &Path) -> String {
        let body =
            super::fixtures::proposal().replace("## Visual change\nNo", "## Visual change\nYes");
        let created: Created = serde_json::from_slice(&ok(
            home,
            home,
            &[
                "new", "Work", "--body", &body, "--labels", "design", "--json",
            ],
        ))
        .unwrap();
        schedule_card(home, &created.id);
        created.id
    }

    fn stopped_start(home: &Path, id: &str, kind: &str) {
        use docket_core::column::{Actor, Column, Event, Run};
        assert_eq!(read(home, home).granted[0].job, kind);
        move_saved_card(home, id, Event::PickUp, Actor::Coordinator, Run::Running);
        herdr(home, &[(id, "working")]);
        assert_eq!(read(home, home).running, Some(1));
        assert_eq!(saved_card(home, id).column(), Column::InProgress);
        herdr(home, &[(id, "done")]);
        assert!(read(home, home).granted.is_empty());
        let events: Vec<String> = lines(home)
            .into_iter()
            .filter(|line| line.ticket == id)
            .map(|line| line.event)
            .collect();
        assert_eq!(
            events,
            ["startable", "waiting", "granted", "started", "freed"]
        );
    }

    #[test]
    fn a_start_with_no_terminal_or_report_rejoins_as_its_original_kind() {
        for kind in ["new", "design_round"] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            herdr(&home, &[]);
            let id = if kind == "new" {
                scheduled_ticket(&home, &home, &[])
            } else {
                go_design(&home)
            };
            stopped_start(&home, &id, kind);

            herdr(&home, &[("other-1", "working")]);
            reschedule_card(&home, &id);
            let waiting = read(&home, &home);
            assert!(waiting.granted.is_empty(), "{waiting:?}");
            assert_eq!(
                waiting.waiting.first().map(|w| w.ticket.as_str()),
                Some(id.as_str()),
                "{kind}: {waiting:?}"
            );
            assert_eq!(waiting.waiting[0].job, kind);

            herdr(&home, &[]);
            let granted = read(&home, &home);
            assert_eq!(granted.next, [id]);
            assert_eq!(granted.granted[0].job, kind);
        }
    }

    #[test]
    fn a_stopped_build_with_a_report_stays_out_of_the_line() {
        for kind in ["design_round", "new"] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            herdr(&home, &[]);
            let id = if kind == "new" {
                scheduled_ticket(&home, &home, &[])
            } else {
                go_design(&home)
            };
            stopped_start(&home, &id, kind);
            let folder = home.join("builds").join(&id);
            std::fs::create_dir_all(&folder).unwrap();
            File::create(folder.join("report.md")).unwrap();
            herdr(&home, &[]);

            let shown = read(&home, &home);
            assert!(
                shown.waiting.is_empty() && shown.granted.is_empty(),
                "{kind}: {shown:?}"
            );
            assert!(shown.next.is_empty(), "{shown:?}");
        }
    }

    #[test]
    fn a_reported_design_round_stays_out_until_the_owner_rejects_the_design() {
        use docket_core::column::{Actor, Event, Run};
        #[derive(Deserialize)]
        struct DesignQuestion {
            id: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        git(
            &home,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/demo/alpha.git",
            ],
        );
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        stopped_start(&home, &id, "design_round");
        let folder = home.join("builds").join(&id);
        std::fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("report.md")).unwrap();
        move_saved_card(&home, &id, Event::HandOff, Actor::Worker, Run::HandedOff);
        let image = format!(
            "https://github.com/demo/alpha/blob/{}/{id}/badge/a.png?raw=true",
            "a".repeat(40)
        );
        let options = format!(r#"{{"Blue":{{"badge":["{image}"]}},"Neither":{{}}}}"#);
        let question: DesignQuestion = serde_json::from_slice(&ok(
            &home,
            &home,
            &[
                "question",
                "new",
                "--ticket",
                &id,
                "--kind",
                "design",
                "--title",
                "Badge",
                "--ask",
                "Which badge?",
                "--option",
                "Blue",
                "--option",
                "Neither",
                "--evidence",
                &image,
                "--design-options",
                &options,
            ],
        ))
        .unwrap();
        herdr(&home, &[]);
        let pending = read(&home, &home);
        assert!(
            pending.waiting.is_empty() && pending.granted.is_empty(),
            "{pending:?}"
        );

        ok(
            &home,
            &home,
            &[
                "question",
                "answer",
                &question.id,
                "--owner",
                "--pick",
                "Neither",
            ],
        );
        reschedule_card(&home, &id);
        let rejected = read(&home, &home);
        assert_eq!(rejected.next, [id], "{rejected:?}");
        assert_eq!(rejected.granted[0].job, "design_round");
    }

    #[test]
    fn excluded_waiting_for_slot_counts_only_tickets_in_the_line() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        herdr(&home, &[("other-1", "working")]);
        let id = schedule(&home, &home);
        configure(&home, &[&home], "");
        let unranked = read(&home, &home);
        assert!(unranked.waiting.is_empty(), "{unranked:?}");
        let excluded = unranked.excluded.unwrap();
        assert_eq!((excluded.waiting_for_slot, excluded.unclaimed), (0, 1));

        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        let queued = read(&home, &home);
        assert_eq!(queued.waiting[0].ticket, id);
        let excluded = queued.excluded.unwrap();
        assert_eq!((excluded.waiting_for_slot, excluded.unclaimed), (1, 0));
    }

    #[test]
    fn a_design_round_joins_by_itself_reads_granted_and_counts() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 2\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        let ready = ready_row(&home, &home, &id);
        assert_eq!(ready.pickup, "needs_design", "not ranked yet");
        assert_eq!(ready.why.as_deref(), Some("missing"));
        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [id.as_str()]);
        assert_eq!(shown.granted[0].job, "design_round");
        assert_eq!(shown.next, std::slice::from_ref(&id));
        assert_eq!(pickup(&home, &home, &id), "granted");
        herdr(&home, &[(&id, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));
        let started = lines(&home)
            .into_iter()
            .find(|line| line.event == "started" && line.ticket == id)
            .unwrap();
        assert_eq!(
            (started.job.as_str(), started.ungranted),
            ("design_round", false)
        );
    }

    fn correct_visual_change(home: &Path, id: &str) {
        let body =
            super::fixtures::proposal().replace("## Visual change\nNo", "## Visual change\nYes");
        ok(
            home,
            home,
            &["update", id, "--body", &body, "--labels", "design"],
        );
    }

    #[test]
    fn a_queued_new_job_becomes_a_design_round_when_the_ticket_is_corrected() {
        for already_granted in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            herdr(&home, &[("other-1", "working")]);
            let id = scheduled_ticket(&home, &home, &[]);
            let before = read(&home, &home);
            assert_eq!(before.waiting[0].job, "new");
            let old_grant = if already_granted {
                herdr(&home, &[]);
                let shown = read(&home, &home);
                assert_eq!(shown.granted[0].job, "new");
                Some(shown.granted[0].id.to_string())
            } else {
                None
            };

            correct_visual_change(&home, &id);
            if let Some(grant) = old_grant {
                assert!(
                    refused(&home, &home, &["slot", "redeem", &id, "new", &grant])
                        .contains("no matching unused grant")
                );
            } else {
                let waiting = read(&home, &home);
                assert_eq!(waiting.waiting[0].job, "design_round");
                assert_eq!(waiting.waiting[0].place, before.waiting[0].place);
                herdr(&home, &[]);
            }
            let shown = read(&home, &home);
            assert_eq!(shown.next, [id]);
            assert_eq!(shown.granted[0].job, "design_round");
            assert_eq!(shown.free, Some(0));
        }
    }

    #[test]
    fn a_lapsed_new_grant_from_case_three_rejoins_as_a_design_round() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        let ready = ready_row(&home, &home, &id);
        assert_eq!(ready.pickup, "needs_design");
        assert_eq!(ready.why.as_deref(), Some("missing"));

        // docket-nwi.66 case 3, through the pause-clearing read: the ticket
        // now needs a design round but its journal still has the old job.
        let data = home.join(".local/share/docket");
        std::fs::create_dir_all(&data).unwrap();
        let mut history = File::create(data.join("wait-history.jsonl")).unwrap();
        for (at, event) in [
            ("18:15:44", "startable"),
            ("18:15:44", "waiting"),
            ("23:31:29", "granted"),
            ("23:41:29", "lapsed"),
            ("23:41:56", "seen"),
        ] {
            writeln!(history, r#"{{"at":"2026-12-21T{at}Z","event":"{event}","project":"apple","ticket":"{id}","job":"new","go_at":"2026-12-21T05:00:00Z"}}"#).unwrap();
        }

        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [id.as_str()]);
        assert_eq!(shown.granted[0].job, "design_round");
        assert_eq!(read(&home, &home).granted[0].id, shown.granted[0].id);
        let saved = lines(&home);
        assert_eq!(
            saved.iter().filter(|line| line.event == "lapsed").count(),
            1
        );
        assert_eq!(
            saved
                .iter()
                .filter(|line| line.event == "granted" && line.job == "new")
                .count(),
            1
        );
    }

    #[test]
    fn design_correction_does_not_change_a_redeemed_launch_until_it_fails() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &[]);
        let grant = read(&home, &home).granted[0].id.to_string();
        ok(&home, &home, &["slot", "redeem", &id, "new", &grant]);
        correct_visual_change(&home, &id);
        let shown = read(&home, &home);
        assert_eq!(shown.launching[0].id.to_string(), grant);
        assert!(shown.granted.is_empty());
        assert_eq!(shown.free, Some(0));

        ok(&home, &home, &["slot", "launch-failed", &id, &grant]);
        assert_eq!(lines(&home).last().unwrap().event, "launch_failed");
        let next = read(&home, &home);
        assert_eq!(tickets(&next.granted), [id.as_str()]);
        assert_eq!(next.granted[0].job, "design_round");
    }

    fn design_origin(home: &Path) {
        git(
            home,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/test/apple.git",
            ],
        );
    }

    fn approve_design_pick(home: &Path, id: &str) {
        design_origin(home);
        let image = format!(
            "https://github.com/test/apple/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/{id}/badge/blue.png?raw=true"
        );
        let options = format!(r#"{{"Blue":{{"badge":{{"after":"{image}"}}}},"Neither":{{}}}}"#);
        let question: docket_core::question::Question = serde_json::from_slice(&ok(
            home,
            home,
            &[
                "question",
                "new",
                "--ticket",
                id,
                "--kind",
                "design",
                "--title",
                "Badge",
                "--ask",
                "Which badge?",
                "--option",
                "Blue",
                "--option",
                "Neither",
                "--evidence",
                &image,
                "--design-options",
                &options,
                "--json",
            ],
        ))
        .unwrap();
        assert_eq!(pickup(home, home, id), "needs_design");
        ok(
            home,
            home,
            &[
                "question",
                "answer",
                &question.header.id,
                "--owner",
                "--pick",
                "Blue",
            ],
        );
    }

    #[test]
    fn a_waiting_design_round_changes_to_the_build_after_its_pick() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[("other-1", "working")]);
        let id = go_design(&home);
        assert_eq!(read(&home, &home).waiting[0].job, "design_round");
        assert_eq!(pickup(&home, &home, &id), "waiting_for_slot");

        // The design reports and the owner picks between slot reads. The
        // machine still has the old waiting record, not a finished turn.
        let folder = home.join("builds").join(&id);
        std::fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("report.md")).unwrap();
        approve_design_pick(&home, &id);

        let after = read(&home, &home);
        assert!(after.granted.is_empty());
        assert_eq!(after.waiting[0].ticket, id);
        assert_eq!(after.waiting[0].job, "after_pick");
        let history = lines(&home);
        let latest = history.iter().rfind(|line| line.ticket == id).unwrap();
        assert_eq!(latest.event, "waiting");
        assert_eq!(latest.job, "after_pick");
        assert_eq!(pickup(&home, &home, &id), "waiting_for_slot");
        assert_eq!(read(&home, &home).waiting[0].job, "after_pick");
        assert_eq!(lines(&home).len(), history.len());

        herdr(&home, &[]);
        let after = read(&home, &home);
        assert_eq!(tickets(&after.granted), [id.as_str()]);
        assert_eq!(after.granted[0].job, "after_pick");
        assert_eq!(pickup(&home, &home, &id), "granted");
    }

    #[test]
    fn an_approved_pick_with_no_earlier_job_joins_as_new_work() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        approve_design_pick(&home, &id);
        assert_eq!(pickup(&home, &home, &id), "unclaimed");
        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [id.as_str()]);
        assert_eq!(shown.granted[0].job, "new");
    }

    #[test]
    fn an_approved_pick_does_not_rekind_a_live_design_grant_or_autojoin_after_it_stops() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        let before = read(&home, &home);
        approve_design_pick(&home, &id);

        let approved = read(&home, &home);
        assert_eq!(approved.granted[0].job, "design_round");
        assert_eq!(approved.granted[0].at, before.granted[0].at);
        herdr(&home, &[(&id, "working")]);
        assert_eq!(read(&home, &home).running, Some(1));
        let history = lines(&home);
        let started = history.iter().rfind(|line| line.ticket == id).unwrap();
        assert_eq!(started.event, "started");
        assert_eq!(started.job, "design_round");
        assert!(!started.ungranted);
        assert_eq!(read(&home, &home).running, Some(1));
        assert_eq!(lines(&home).len(), history.len());

        herdr(&home, &[(&id, "done")]);
        let stopped = read(&home, &home);
        assert!(stopped.granted.is_empty() && stopped.waiting.is_empty());
        herdr(&home, &[]);
        let closed = read(&home, &home);
        assert!(
            closed.granted.is_empty() && closed.waiting.is_empty(),
            "{closed:?}"
        );
        let asked: Asked = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "ask", &id, "after_pick", "--json"],
        ))
        .unwrap();
        assert_eq!(asked.state, "granted");
        assert_eq!(asked.job, "after_pick");
    }

    #[test]
    fn a_choice_keeps_a_waiting_design_round_in_place() {
        ordinary_question_keeps_design_place("choice");
    }

    #[test]
    fn a_confirmation_keeps_a_waiting_design_round_in_place() {
        ordinary_question_keeps_design_place("confirm");
    }

    fn ordinary_question_keeps_design_place(kind: &str) {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[("other-1", "working")]);
        design_origin(&home);
        go_design(&home);
        go_design(&home);
        let queue = || {
            read(&home, &home)
                .waiting
                .into_iter()
                .map(|row| (row.ticket, row.place))
                .collect::<Vec<_>>()
        };
        let before = queue();
        assert_eq!(before.len(), 2);
        let id = &before[0].0;
        assert_eq!(pickup(&home, &home, id), "waiting_for_slot");
        let image = format!(
            "https://github.com/test/apple/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/{id}/demo/a.png?raw=true"
        );
        let second = image.replace("a.png", "b.png");
        let mut args = vec![
            "question",
            "new",
            "--ticket",
            id,
            "--kind",
            kind,
            "--title",
            "Verify fixture",
            "--ask",
            "Which fixture should we use for the check?",
        ];
        if kind == "choice" {
            args.extend([
                "--option",
                "First",
                "--option",
                "Second",
                "--evidence",
                &image,
                "--evidence",
                &second,
            ]);
        }
        ok(&home, &home, &args);
        assert_eq!(queue(), before, "an open {kind} changed the queue");
        assert_eq!(pickup(&home, &home, id), "waiting_for_slot", "{kind}");
    }

    #[test]
    fn a_waiting_design_round_leaves_only_until_its_pick_is_withdrawn() {
        #[derive(Deserialize)]
        struct Proposal {
            id: String,
        }
        #[derive(Deserialize)]
        struct Ready {
            id: String,
            pickup: String,
            why: String,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[("other-1", "working")]);
        design_origin(&home);
        let id = go_design(&home);
        let before = read(&home, &home);
        assert_eq!(before.waiting[0].ticket, id);
        let image = format!(
            "https://github.com/test/apple/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/{id}/badge/a.png?raw=true"
        );
        let options = format!(r#"{{"Blue":{{"badge":{{"after":"{image}"}}}},"Neither":{{}}}}"#);
        let proposal: Proposal = serde_json::from_slice(&ok(
            &home,
            &home,
            &[
                "question",
                "new",
                "--ticket",
                &id,
                "--kind",
                "design",
                "--title",
                "Pick a badge",
                "--ask",
                "Which badge should we show?",
                "--option",
                "Blue",
                "--option",
                "Neither",
                "--evidence",
                &image,
                "--design-options",
                &options,
                "--json",
            ],
        ))
        .unwrap();
        assert_eq!(read(&home, &home).waiting, Vec::<Waiting>::new());
        let rows: Vec<Ready> =
            serde_json::from_slice(&ok(&home, &home, &["ready", "--go", "--json"])).unwrap();
        let row = rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(row.pickup, "needs_design");
        assert_eq!(row.why, "pending");

        ok(&home, &home, &["question", "withdraw", &proposal.id]);
        let shown = read(&home, &home);
        assert_eq!(shown.waiting[0].ticket, id, "{shown:?}");
        assert_eq!(pickup(&home, &home, &id), "waiting_for_slot");
    }

    fn specify_with_legacy_label(home: &Path, id: &str) {
        let path = home.join("tickets").join(format!("{id}.md"));
        let body = std::fs::read_to_string(&path).unwrap().replace(
            "## Visual change\nYes",
            "## Visual change\nSpecified\n> Keep the old layout.",
        );
        assert!(body.contains("labels: [\"design\"]"));
        assert!(body.contains("## Visual change\nSpecified"));
        File::create(path)
            .unwrap()
            .write_all(body.as_bytes())
            .unwrap();
    }

    #[test]
    fn an_approved_specified_ticket_with_a_design_label_grants_new_work() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        specify_with_legacy_label(&home, &id);
        let shown = read(&home, &home);
        assert_eq!(tickets(&shown.granted), [id.as_str()]);
        assert_eq!(shown.granted[0].job, "new");
        assert_eq!(shown.next, [id]);
    }

    #[test]
    fn an_unstarted_design_round_rejoins_as_new_when_specified() {
        for occupied in [&[][..], &[("other-1", "working")][..]] {
            let dir = tempfile::tempdir().unwrap();
            let home = root_path(&dir);
            project(&home, &home, "apple");
            configure(&home, &[&home], "[builds]\nglobal = 1\n");
            herdr(&home, occupied);
            let id = go_design(&home);
            let before = read(&home, &home);
            if occupied.is_empty() {
                assert_eq!(before.granted[0].job, "design_round");
            } else {
                assert_eq!(before.granted.len(), 0);
                assert_eq!(before.waiting[0].ticket, id);
            }
            specify_with_legacy_label(&home, &id);
            herdr(&home, &[]);
            let after = read(&home, &home);
            assert_eq!(tickets(&after.granted), [id.as_str()]);
            assert_eq!(after.granted[0].job, "new", "occupied: {occupied:?}");
            assert_eq!(read(&home, &home).granted[0].job, "new");
            assert!(lines(&home).iter().any(|line| {
                line.ticket == id && line.event == "left" && line.job == "design_round"
            }));
        }
    }

    #[test]
    fn a_live_design_round_keeps_its_kind_when_specified() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[]);
        let id = go_design(&home);
        assert_eq!(read(&home, &home).granted[0].job, "design_round");
        specify_with_legacy_label(&home, &id);
        herdr(&home, &[(&id, "working")]);
        let after = read(&home, &home);
        assert_eq!(after.running, Some(1));
        assert_eq!(after.granted.len(), 0);
        let latest = lines(&home)
            .into_iter()
            .rfind(|line| line.ticket == id)
            .unwrap();
        assert_eq!(
            (latest.event.as_str(), latest.job.as_str()),
            ("started", "design_round")
        );
        assert!(!latest.ungranted);
    }

    #[test]
    fn an_ungranted_turn_counts_over_the_total_and_capacity_warns() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[("other-1", "working"), ("other-2", "working")]);
        let shown = read(&home, &home);
        assert_eq!((shown.running, shown.free), (Some(2), Some(0)));
        let warned: Vec<(&str, &str)> = shown
            .ungranted
            .iter()
            .map(|run| (run.ticket.as_str(), run.warning.as_str()))
            .collect();
        assert_eq!(
            warned,
            [
                ("other-1", "Started without a slot grant"),
                ("other-2", "Started without a slot grant")
            ]
        );
    }

    #[test]
    fn free_subtracts_live_grants_from_the_total() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 3\n");
        herdr(&home, &[]);
        scheduled_ticket(&home, &home, &[]);
        let shown = read(&home, &home);
        assert_eq!((shown.remaining, shown.free), (Some(3), Some(2)));
    }

    /// A brief is not a start; a Ready card can still be waiting for its slot.
    #[test]
    fn a_briefed_ready_card_in_line_is_waiting_for_a_slot_not_stalled() {
        #[derive(Deserialize)]
        struct Report {
            tickets: Vec<Row>,
        }
        #[derive(Debug, Deserialize)]
        struct Row {
            id: String,
            accounted: Account,
        }
        #[derive(Debug, Deserialize)]
        struct Account {
            kind: String,
            place: Option<usize>,
        }
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 1\n");
        herdr(&home, &[("other-1", "working")]);
        for _ in 0..4 {
            scheduled_ticket(&home, &home, &[]);
        }
        let shown = read(&home, &home);
        let third = shown
            .waiting
            .iter()
            .find(|w| w.place == Some(3))
            .unwrap()
            .ticket
            .clone();
        assert_eq!(
            saved_card(&home, &third).column(),
            docket_core::column::Column::Ready
        );
        let folder = home.join("builds").join(&third);
        std::fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("brief.md")).unwrap();
        let report: Report =
            serde_json::from_slice(&ok(&home, &home, &["stalled", "--json"])).unwrap();
        let row = report.tickets.iter().find(|row| row.id == third).unwrap();
        assert_eq!(
            (row.accounted.kind.as_str(), row.accounted.place),
            ("waiting_for_slot", Some(3)),
            "{row:?}"
        );
    }

    #[test]
    fn stalled_slot_waits_name_a_fix_round_without_listing_occupied_slots() {
        #[derive(Deserialize)]
        struct Report {
            slot_waits: Vec<SlotWait>,
        }
        #[derive(Debug, Eq, PartialEq, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct SlotWait {
            ticket: String,
            job: String,
        }

        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 2\n");
        let running = scheduled_ticket(&home, &home, &[]);
        let granted = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&running, "working")]);
        let occupied = read(&home, &home);
        assert_eq!(occupied.running, Some(1));
        assert_eq!(tickets(&occupied.granted), [granted.as_str()]);
        let report = String::from_utf8(ok(&home, &home, &["stalled", "--json"])).unwrap();
        assert!(!report.contains("\"slot_waits\":"), "{report}");

        let fix = scheduled_ticket(&home, &home, &[]);
        herdr(&home, &[(&running, "working"), (&fix, "done")]);
        let asked: Asked = serde_json::from_slice(&ok(
            &home,
            &home,
            &["slot", "ask", &fix, "fix_round", "--json"],
        ))
        .unwrap();
        assert_eq!(asked.state, "waiting");
        let lock = home
            .join(".local/share/docket")
            .join(docket_core::slots::history::LOCK);
        std::fs::remove_file(&lock).unwrap();

        let report: Report =
            serde_json::from_slice(&ok(&home, &home, &["stalled", "--json"])).unwrap();
        assert_eq!(
            report.slot_waits,
            [SlotWait {
                ticket: fix,
                job: "fix_round".into(),
            }]
        );
        assert!(!lock.exists(), "stalled must not run capacity ranking");
    }

    #[test]
    fn ready_map_task_is_ranked_but_the_map_itself_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let home = root_path(&dir);
        project(&home, &home, "apple");
        configure(&home, &[&home], "[builds]\nglobal = 2\n");
        herdr(&home, &[]);
        let id = scheduled_ticket(&home, &home, &["--labels", "wayfinder:task"]);
        let map = create(&home, &home, &["--labels", "wayfinder:map"]).id;
        assert!(
            !docket_core::Repository::load(&home)
                .unwrap()
                .get(&map)
                .unwrap()
                .on_board()
        );
        let shown = read(&home, &home);
        assert_eq!(shown.granted.len(), 1, "{shown:?}");
        assert_eq!(shown.granted[0].ticket, id);
        assert_eq!(shown.granted[0].job, "new");
        assert!(shown.waiting.is_empty(), "{shown:?}");
        assert_eq!(shown.free, Some(1));
        assert!(lines(&home).iter().all(|line| line.ticket != map));
    }
}
