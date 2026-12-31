use docket_core::column::{Column, Move};
use docket_wire::connect::{
    AnswerOutcome, DeliveryRefusalReason, FinishOutcome, FromDocket, FromForeman, Merge, OpenRun,
    Picture, Pictures, Question, RefusalCode, Request, RunState, VERSION,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{BufRead as _, BufReader, Write as _},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

const PULL: &str = "https://github.com/demo/app/pull/42";
const OLD_HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEW_HEAD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

struct Machine {
    _home: tempfile::TempDir,
    home: PathBuf,
    root: PathBuf,
    base: String,
}

impl Machine {
    fn new() -> Self {
        Self::project("demo")
    }

    fn project(prefix: &str) -> Self {
        let dir = tempfile::tempdir().expect("scratch home");
        let home = dir.path().canonicalize().expect("canonical home");
        let root = home.join("project");
        fs::create_dir_all(&root).expect("checkout folder");
        git(&root, &["init", "--initial-branch=main", "--quiet"]);
        git(&root, &["commit", "--allow-empty", "-m", "Base"]);
        let base = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["remote", "add", "origin", "/no-forge/project"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", &base]);
        git(
            &root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        fs::create_dir_all(home.join("bin")).expect("bin folder");
        super::executable::install(
            &home.join("bin/hc"),
            "#!/bin/sh\n[ \"$1\" = ls ] && printf '%s\\n' '{\"terminals\":[]}'\n",
            0o700,
        );
        put(
            &home.join("docket/config.toml"),
            &format!(
                "repos = [{:?}]\n[builds]\nglobal = 1\n",
                root.display().to_string()
            ),
        );
        let machine = Self {
            _home: dir,
            home,
            root,
            base,
        };
        machine.exec(&["init", "--prefix", prefix]);
        machine
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(&self.root)
            .envs(super::support::sandbox(&self.home))
            .env("HC_TERMINAL_ID", "t1")
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.home.join("bin").display()),
            )
            .env("TZ", "UTC")
            .args(args);
        command
    }

    fn exec(&self, args: &[&str]) -> Vec<u8> {
        let out = self.command(args).output().expect("run docket");
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    }

    fn read<T: DeserializeOwned>(&self, args: &[&str]) -> T {
        serde_json::from_slice(&self.exec(args)).expect("JSON response")
    }

    fn ticket(&self, title: &str) -> String {
        let ticket: HasId = self.read(&[
            "new",
            title,
            "--body",
            super::fixtures::proposal(),
            "--json",
        ]);
        ticket.id
    }

    fn session(&self) -> Peer {
        // A real foreman need not start in a ticket checkout.
        Peer::start(self.command(&["connect"]).current_dir(&self.home))
    }

    fn coordinator(&self) {
        super::executable::install(
            &self.home.join("bin/hc"),
            &format!(
                r#"#!/bin/sh
case "$1" in
ls)
    if test -f "$HOME/legacy-build"; then
        echo '{{"terminals":[{{"address":"t42","state":"live"}},{{"address":"t43","state":"live"}}]}}'
    else
        echo '{{"terminals":[{{"address":"t42","state":"live"}}]}}'
    fi ;;
get)
    case "$2" in
    t42) echo '{{"address":"t42","state":"live","cwd":"{root}","labels":{{"role":"coordinator"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"working"}}}}' ;;
    t43) read -r ticket < "$HOME/legacy-build"
         printf '{{"address":"t43","state":"live","cwd":"{root}","labels":{{"ticket":"%s"}},"foreground":{{"name":"pi"}},"status":{{"app":"pi","state":"done"}},"created_ms":42,"turn":1}}\n' "$ticket" ;;
    esac ;;
send) echo "$*" >> "$HOME/sends"; echo '{{}}' ;;
*) exit 1 ;;
esac
"#,
                root = self.root.display(),
            ),
            0o700,
        );
    }

    fn legacy_terminal(&self, ticket: &str, grant: Option<usize>, state: &str, turn: u32) {
        let launch = grant.map_or_else(String::new, |id| format!(r#", "docket.launch":"{id}""#));
        super::executable::install(
            &self.home.join("bin/hc"),
            &format!(
                r#"#!/bin/sh
case "$1" in
ls) if [ -f "$HOME/legacy-one-scan" ]; then
        if [ -f "$HOME/legacy-first-scan" ]; then echo '{{"terminals":[]}}'; exit 0; fi
        : > "$HOME/legacy-first-scan"
    fi
    echo '{{"terminals":[{{"address":"t42","state":"live"}}]}}' ;;
get) echo '{{"address":"t42","state":"live","labels":{{"ticket":"{ticket}"{launch}}},"status":{{"app":"pi","state":"{state}"}},"foreground":{{"name":"pi"}},"created_ms":42,"turn":{turn}}}' ;;
*) exit 1 ;;
esac
"#
            ),
            0o700,
        );
    }

    fn messages(&self) -> String {
        match fs::read_to_string(self.home.join("sends")) {
            Ok(messages) => messages,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => panic!("Read Herdr sends: {error}"),
        }
    }

    fn forge(&self) {
        git(
            &self.root,
            &["remote", "set-url", "origin", "git@github.com:demo/app.git"],
        );
        super::executable::install(
            &self.home.join("bin/gh"),
            concat!(
                "#!/bin/sh\necho \"$1 $2\" >> \"$HOME/gh-calls\"\ncase \"$1 $2\" in\n",
                "'pr view') case \"$3\" in\n",
                "*/43) /usr/bin/cat \"$HOME/work-pull.json\" ;;\n",
                "*) /usr/bin/cat \"$HOME/pull.json\" ;;\nesac ;;\n",
                "'pr list') if [ -f \"$HOME/open-pulls.json\" ]; then /usr/bin/cat \"$HOME/open-pulls.json\"; else echo '[]'; fi ;;\n",
                "*) case \"$*\" in\n",
                "'api repos/demo/app/pulls/42/files?per_page=100&page=1 '*)\n",
                "    if [ -f \"$HOME/after-files.json\" ]; then /usr/bin/mv \"$HOME/after-files.json\" \"$HOME/pull.json\"; fi\n",
                "    /usr/bin/cat \"$HOME/files.json\" ;;\n",
                "'api repos/demo/app/pulls/42/files?per_page=100&page=2 '*) /usr/bin/cat \"$HOME/files-2.json\" ;;\n",
                "'api repos/demo/app/pulls/43/files?per_page=100&page=1 '*) /usr/bin/cat \"$HOME/work-files.json\" ;;\n",
                "'api repos/demo/app/git/ref/heads/main --hostname github.com') /usr/bin/cat \"$HOME/live-base.json\" ;;\n",
                "*) exit 1 ;;\nesac ;;\nesac\n",
            ),
            0o700,
        );
    }

    fn pull(&self, ticket: &str, head: &str, state: &str) {
        put(
            &self.home.join("pull.json"),
            &format!(
                r#"{{"url":"{PULL}","state":"{state}","headRefOid":"{head}","headRefName":"feat/{ticket}-work","baseRefName":"main"}}"#
            ),
        );
    }

    fn approve(&self, head: &str) {
        self.approve_pull(PULL, head);
    }

    fn approve_pull(&self, pull: &str, head: &str) {
        let number = pull.rsplit('/').next().unwrap();
        put(
            &self.root.join(format!(
                ".git/docket/approvals/demo/app/{number}/{head}.json"
            )),
            &format!(
                r#"{{"version":1,"pull":"{pull}","head":"{head}","by":"owner","source":"window","at":"2026-12-15T00:00:00Z"}}"#
            ),
        );
    }
}

fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    File::create(path)
        .expect("fixture file")
        .write_all(text.as_bytes())
        .expect("fixture content");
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
        .expect("run git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .expect("UTF-8 git response")
        .trim()
        .to_owned()
}

#[derive(Deserialize)]
struct HasId {
    id: String,
}

#[derive(Deserialize)]
struct Capacity {
    running: usize,
    granted: Vec<Grant>,
}

#[derive(Deserialize)]
struct Grant {
    id: usize,
    ticket: String,
}

#[derive(Deserialize)]
struct TicketState {
    projects: Vec<TicketStateProject>,
}

#[derive(Deserialize)]
struct TicketStateProject {
    tickets: Vec<TicketStateRow>,
}

#[derive(Deserialize)]
struct TicketStateRow {
    id: String,
    deck: Option<Deck>,
}

#[derive(Debug, Deserialize)]
struct Deck {
    kind: String,
}

#[derive(Deserialize)]
struct Shown {
    status: String,
    foreman: Option<ForemanView>,
}

#[derive(Deserialize)]
struct ForemanView {
    connected: bool,
    stage: Vec<String>,
    run: String,
    state: String,
    refusal: Option<DeliveryRefusal>,
}

#[derive(Deserialize)]
struct DeliveryRefusal {
    id: Option<String>,
    reason: String,
}

#[derive(Deserialize)]
struct RunLedger {
    runs: BTreeMap<String, LedgerRun>,
}

#[derive(Deserialize)]
struct LedgerRun {
    finished: EndReceipt,
}

#[derive(Deserialize)]
struct EndReceipt {
    ended_by: String,
    summary: String,
    outcome: FinishOutcome,
}

struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    output: Receiver<FromDocket>,
}

impl Peer {
    fn start(command: &mut Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start docket connect");
        let input = child.stdin.take();
        let stdout = child.stdout.take().expect("stdout pipe");
        let (tx, output) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let frame = serde_json::from_str(&line.expect("connection line"))
                    .expect("connection frame");
                if tx.send(frame).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            output,
        }
    }

    fn send(&mut self, frame: &FromForeman) {
        let input = self.input.as_mut().expect("stdin pipe");
        serde_json::to_writer(&mut *input, frame).expect("send frame");
        writeln!(input).expect("send frame terminator");
    }

    fn send_raw(&mut self, frame: &str) {
        writeln!(self.input.as_mut().expect("stdin pipe"), "{frame}").expect("send raw frame");
    }

    fn next(&self) -> FromDocket {
        self.output
            .recv_timeout(Duration::from_secs(20))
            .expect("docket frame")
    }

    fn hello(&mut self, runs: &[&str]) -> Vec<OpenRun> {
        self.send(&FromForeman::Hello {
            version: VERSION,
            runs: runs.iter().map(|id| (*id).to_owned()).collect(),
        });
        let reply = self.next();
        let FromDocket::Hello {
            version: VERSION,
            runs,
        } = reply
        else {
            panic!("expected hello: {reply:?}");
        };
        runs
    }

    fn ack(&mut self, id: &str) {
        self.send(&FromForeman::Ack { id: id.into() });
    }

    fn apply(&mut self, frame: &FromForeman, id: &str) {
        self.send(frame);
        assert_eq!(self.next(), FromDocket::Ack { id: id.into() });
    }

    fn refused(&self, code: RefusalCode) {
        let reply = self.next();
        assert!(
            matches!(reply, FromDocket::Refusal { code: got, .. } if got == code),
            "{reply:?}"
        );
    }

    fn disconnect(mut self) {
        drop(self.input.take());
        assert!(self.child.wait().expect("wait for docket").success());
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

fn open(run: &str, ticket: &str, state: RunState) -> [OpenRun; 1] {
    [OpenRun {
        run: run.into(),
        ticket: ticket.into(),
        state,
    }]
}

fn start(frame: &FromDocket) -> (&str, &str, &str, &str) {
    let FromDocket::Start {
        id,
        run,
        ticket,
        base_commit,
        ..
    } = frame
    else {
        panic!("expected start, got {frame:?}");
    };
    (id, run, ticket, base_commit)
}

fn progress(run: &str) -> FromForeman {
    FromForeman::Progress {
        id: "p1".into(),
        run: run.into(),
        stage: vec!["work".into(), "research".into()],
        note: "Started".into(),
    }
}

fn finish(run: &str, id: &str, outcome: FinishOutcome, commit: Option<&str>) -> FromForeman {
    FromForeman::Finish {
        id: id.into(),
        run: run.into(),
        outcome,
        summary: "Work is over.".into(),
        commit: commit.map(str::to_owned),
        after_merge: Vec::new(),
    }
}

#[test]
fn a_second_connection_and_unsupported_version_receive_refusals() {
    let machine = Machine::new();
    let mut first = machine.session();
    assert_eq!(first.hello(&[]), []);
    machine.session().refused(RefusalCode::Unavailable);
    first.disconnect();
    let mut peer = machine.session();
    peer.send(&FromForeman::Hello {
        version: 999,
        runs: Vec::new(),
    });
    peer.refused(RefusalCode::NotAllowed);
}

fn card(machine: &Machine, ticket: &str) -> Move {
    let text = fs::read_to_string(machine.root.join(format!("tickets/{ticket}.column.json")))
        .expect("saved move");
    serde_json::from_str(&text).expect("column JSON")
}

fn move_card(machine: &Machine, ticket: &str, change: docket_core::column::Change<'_>) -> Move {
    let last = card(machine, ticket);
    docket_core::Repository::move_column(&machine.root, ticket, Some(&last), change)
        .expect("move card")
}

fn schedule_card(machine: &Machine, ticket: &str) -> Move {
    use docket_core::{
        Repository,
        column::{Actor, Change, Event, Run},
    };
    Repository::move_column(
        &machine.root,
        ticket,
        None,
        Change {
            cause: Event::Schedule,
            actor: Actor::Owner,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .expect("schedule card");
    card(machine, ticket)
}

#[test]
fn all_ready_cards_are_offered_without_a_slot_limit() {
    let machine = Machine::new();
    let other = Machine::project("other");
    let body = super::fixtures::proposal()
        .replace("## Touches\n", "## Touches\nPaths:\n- `shared.rs`\n\n");
    let mut tickets = BTreeMap::new();
    for project in [&machine, &other] {
        for n in 0..5 {
            let title = format!("Ready {n}");
            let ticket: HasId = project.read(&["new", &title, "--body", &body, "--json"]);
            schedule_card(project, &ticket.id);
            tickets.insert(ticket.id, &project.base);
        }
    }
    let previous: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(previous.granted.len(), 1);
    // Neither the old machine pause, project cap nor collision rule can delay these cards.
    put(&other.root.join(".git/docket/build-limit"), "0\n");
    put(
        &machine.home.join("docket/config.toml"),
        &format!(
            "repos = [{:?}, {:?}]\ncollision_enforce = ['demo']\n[builds]\nglobal = 0\norder = [{:?}]\n",
            machine.root, other.root, other.root,
        ),
    );
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let mut pending = BTreeMap::new();
    let mut remaining = tickets;
    for n in 0..10 {
        let frame = peer.next();
        let (id, _, ticket, base) = start(&frame);
        assert_eq!(remaining.remove(ticket).expect("new offer"), base);
        if n < 5 {
            peer.ack(id);
        } else {
            pending.insert(id.to_owned(), frame);
        }
    }
    assert!(remaining.is_empty());
    peer.disconnect();

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]).len(), 10);
    for _ in 0..5 {
        let frame = peer.next();
        let (id, _, _, _) = start(&frame);
        assert_eq!(pending.remove(id).expect("original delivery ID"), frame);
        peer.ack(id);
    }
    assert!(pending.is_empty());
    assert!(matches!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    peer.disconnect();
}

#[test]
fn a_failed_run_is_not_offered_again_until_its_card_returns_to_ready() {
    let machine = Machine::new();
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", machine.root),
    );
    let ticket = machine.ticket("A run that will fail");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    peer.apply(&finish(run, "f1", FinishOutcome::Failed, None), "f1");
    assert_eq!(card(&machine, &ticket).column(), Column::Blocked);
    peer.disconnect();

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    assert!(matches!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    machine.exec(&["column", "clear", &ticket]);
    let offer = peer.next();
    let (_, new_run, new_ticket, _) = start(&offer);
    assert_eq!(new_ticket, ticket);
    assert_ne!(new_run, run);
    peer.disconnect();
}

#[test]
fn one_start_and_one_owner_answer_survive_restarts() {
    let machine = Machine::new();
    let first = machine.ticket("First");
    let second = machine.ticket("Next");
    machine.exec(&["dep", "add", &second, &first]);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    schedule_card(&machine, &first);
    let offer = peer.next();
    let scheduled = card(&machine, &first);
    let (start_id, run, ticket, base) = start(&offer);
    assert_eq!((ticket, base), (first.as_str(), machine.base.as_str()));
    schedule_card(&machine, &second);
    drop(peer); // kill docket before the offer is acknowledged

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), open(run, &first, RunState::Offered));
    assert_eq!(peer.next(), offer);
    let pending: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(pending.running, 1);
    assert_eq!(card(&machine, &first), scheduled);
    peer.ack(start_id);
    peer.apply(&progress(run), "p1");
    let picked_up = card(&machine, &first);
    assert_eq!(picked_up.column(), Column::InProgress);
    peer.disconnect(); // A disconnect must not end the run.
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    assert_eq!(capacity.granted.len(), 0);
    let shown: Shown = machine.read(&["show", &first, "--json"]);
    let view = shown.foreman.expect("open run");
    assert!(!view.connected);
    assert_eq!(view.stage, ["work", "research"]);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Working));
    peer.apply(&progress(run), "p1");
    assert_eq!(card(&machine, &first), picked_up);
    let ask = FromForeman::Ask {
        id: "q1".into(),
        run: run.into(),
        ask: "source".into(),
        request: Request::Question(Question {
            title: "Source".into(),
            text: "Which source?".into(),
            options: vec![],
            evidence: vec![],
            recommendation: None,
        }),
    };
    peer.apply(&ask, "q1");
    let questions: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    let [question] = questions;
    let waiting = card(&machine, &first);
    assert_eq!(waiting.column(), Column::Blocked);
    clear_is_refused(&machine, &first);
    assert_eq!(waiting.wait_target(), Some(question.id.as_str()));
    assert_eq!(card(&machine, &first), waiting);
    assert_eq!(
        waiting.public_reason(),
        Some(format!("Waiting for the owner to answer {}.", question.id).as_str())
    );
    peer.disconnect();
    machine.exec(&[
        "question",
        "answer",
        &question.id,
        "--owner",
        "--text",
        "The handbook",
        "--json",
    ]);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Waiting));
    peer.apply(&ask, "q1");
    let answer = peer.next();
    let FromDocket::Answer {
        id,
        ask: ask_name,
        text: Some(text),
        ..
    } = &answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (ask_name.as_str(), text.as_str()),
        ("source", "The handbook")
    );
    drop(peer); // kill docket after sending the result but before acknowledging it

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Waiting));
    assert_eq!(peer.next(), answer);
    assert_eq!(card(&machine, &first), waiting);
    peer.ack(id);
    peer.apply(&progress_with_id(run, "p2"), "p2");
    let resumed = card(&machine, &first);
    assert_eq!(resumed.column(), Column::InProgress);
    assert_ne!(resumed, picked_up);
    peer.ack(id);
    peer.apply(&ask, "q1");
    assert_eq!(card(&machine, &first), resumed);
    finish_and_replay(&machine, peer, run, &first, &second);
}

fn finish_and_replay(machine: &Machine, mut peer: Peer, run: &str, first: &str, second: &str) {
    let finished = finish(run, "f1", FinishOutcome::Done, None);
    peer.apply(&finished, "f1");
    let ticket: Shown = machine.read(&["show", first, "--json"]);
    assert_eq!(ticket.status, "closed");
    assert!(ticket.foreman.is_none());
    let next = peer.next();
    let (_, next_run, next_ticket, _) = start(&next);
    assert_eq!(next_ticket, second);
    drop(peer);

    let mut peer = machine.session();
    assert_eq!(
        peer.hello(&[run]),
        open(next_run, second, RunState::Offered)
    );
    assert_eq!(peer.next(), next);
    peer.apply(&finished, "f1");
    peer.disconnect();
}

#[test]
fn a_coordinator_can_record_and_release_a_wait() {
    let machine = Machine::new();
    let ticket = machine.ticket("Coordinator route");
    schedule_card(&machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    machine.exec(&["slot", "self", &ticket]);
    assert_eq!(card(&machine, &ticket).column(), Column::InProgress);

    let wait = [
        "column",
        "wait",
        &ticket,
        "--reason",
        "Waiting for a decision on scope.",
    ];
    machine.exec(&wait);
    let waiting = card(&machine, &ticket);
    assert_eq!(waiting.column(), Column::Blocked);
    assert_eq!(
        waiting.public_reason(),
        Some("Waiting for a decision on scope.")
    );
    machine.exec(&wait);
    assert_eq!(card(&machine, &ticket), waiting);
    machine.exec(&["column", "clear", &ticket]);
    let ready = card(&machine, &ticket);
    assert_eq!(ready.column(), Column::Ready);
    machine.exec(&["column", "clear", &ticket]);
    assert_eq!(card(&machine, &ticket), ready);
}

#[test]
fn a_coordinator_hands_off_a_pull_without_recording_approval() {
    let machine = Machine::new();
    let pull_ticket = machine.ticket("Pull handoff");
    schedule_card(&machine, &pull_ticket);
    machine.exec(&["capacity", "--json"]);
    machine.exec(&["slot", "self", &pull_ticket]);
    let review = move_card(
        &machine,
        &pull_ticket,
        docket_core::column::Change {
            cause: docket_core::column::Event::HandOff,
            actor: docket_core::column::Actor::Worker,
            run: docket_core::column::Run::HandedOff,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    );
    assert_eq!(review.column(), Column::Review);
    assert_ne!(review.cause(), docket_core::column::Event::PullReady);
    assert_eq!(card(&machine, &pull_ticket), review);

    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0, "Review releases the self slot");
    machine.exec(&["slot", "ask", &pull_ticket, "fix_round"]);
    assert_eq!(card(&machine, &pull_ticket).column(), Column::Ready);
    machine.exec(&["slot", "self", &pull_ticket]);
    assert_eq!(card(&machine, &pull_ticket).column(), Column::InProgress);
}

#[test]
fn an_unparseable_offer_without_an_id_is_not_replayed() {
    let machine = Machine::new();
    let first = machine.ticket("Unreadable offer");
    let next = machine.ticket("Next");
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    peer.send(&progress("missing"));
    peer.refused(RefusalCode::UnknownRun);
    schedule_card(&machine, &first);
    let offer = peer.next();
    let (id, run, ticket, _) = start(&offer);
    assert_eq!(ticket, first);
    // Count hello and docket's refusal, not just frames with a delivery ID.
    peer.send_raw(r#"{"type":"refusal","line":3,"reason":"unparseable"}"#);
    peer.disconnect();

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), [], "refused offer still holds its slot");
    let shown: Shown = machine.read(&["show", &first, "--json"]);
    assert_ne!(shown.status, "closed");
    assert_eq!(card(&machine, &first).column(), Column::Blocked);
    let view = shown.foreman.expect("refused run");
    assert_eq!(view.run, run);
    assert_eq!(view.state, "finished");
    let refused = view.refusal.expect("diagnostic");
    assert_eq!(refused.id.as_deref(), Some(id));
    assert_eq!(refused.reason, "unparseable");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0);
    schedule_card(&machine, &next);
    assert_eq!(start(&peer.next()).2, next);
    peer.disconnect();
}

#[test]
fn refusing_a_claimed_start_does_not_release_a_working_runs_slot() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Already claimed");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.apply(&progress(run), "p1");
    peer.send(&FromForeman::Refusal {
        id: Some(id.to_owned()),
        line: None,
        reason: DeliveryRefusalReason::Schema,
    });
    peer.disconnect();

    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Working));
    peer.apply(&progress_with_id(run, "p2"), "p2");
    peer.disconnect();
    assert_eq!(machine.messages(), "");
}

#[test]
fn a_refused_answer_replays_once_per_new_connection_until_acknowledged() {
    let machine = Machine::new();
    let ticket = machine.ticket("Refuse an answer");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    let ask = FromForeman::Ask {
        id: "q1".into(),
        run: run.into(),
        ask: "source".into(),
        request: Request::Question(Question {
            title: "Source".into(),
            text: "Which source?".into(),
            options: vec![],
            evidence: vec![],
            recommendation: None,
        }),
    };
    peer.apply(&ask, "q1");
    let [question]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    machine.exec(&[
        "question",
        "answer",
        &question.id,
        "--owner",
        "--text",
        "The handbook",
    ]);
    let answer = peer.next();
    let FromDocket::Answer { id, .. } = &answer else {
        panic!("expected answer, got {answer:?}");
    };
    peer.send(&FromForeman::Refusal {
        id: Some(id.clone()),
        line: None,
        reason: DeliveryRefusalReason::Schema,
    });
    assert_eq!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    let view = shown.foreman.expect("waiting run");
    assert_eq!(view.state, "waiting");
    let refused = view.refusal.expect("diagnostic");
    assert_eq!(refused.id.as_deref(), Some(id.as_str()));
    assert_eq!(refused.reason, "schema");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    peer.disconnect();

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    assert_eq!(peer.next(), answer);
    assert_eq!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    peer.ack(id);
    peer.apply(&progress_with_id(run, "p2"), "p2");
    peer.apply(&finish(run, "f1", FinishOutcome::Done, None), "f1");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0);
    peer.disconnect();
}

#[test]
fn a_refused_hello_ends_the_session_without_releasing_open_runs() {
    let machine = Machine::new();
    let ticket = machine.ticket("Preserve the run");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    peer.disconnect();

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Working));
    peer.send_raw(r#"{"type":"refusal","reason":"unsupported_version"}"#);
    assert_eq!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    peer.disconnect();
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    let view = shown.foreman.expect("preserved run");
    assert_eq!(view.state, "working");
    assert!(!view.connected);
    assert_eq!(
        view.refusal.expect("diagnostic").reason,
        "unsupported_version"
    );
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Working));
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert!(shown.foreman.expect("reconnected run").refusal.is_none());
    peer.disconnect();
}

#[test]
fn a_closed_offer_can_be_declined_without_leaking_the_slot() {
    let machine = Machine::new();
    machine.coordinator();
    let first = machine.ticket("Close before claim");
    let second = machine.ticket("Next");
    schedule_card(&machine, &first);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    machine.exec(&["close", &first, "--reason", "No longer needed"]);
    schedule_card(&machine, &second);
    peer.send(&progress(run));
    peer.refused(RefusalCode::OutOfDate);
    peer.apply(&finish(run, "f1", FinishOutcome::Stopped, None), "f1");
    assert_eq!(start(&peer.next()).2, second);
    let messages = machine.messages();
    assert!(
        messages.contains(&format!("t42 [docket] Foreman refused to start {first}")),
        "{messages}"
    );
    let shown: Shown = machine.read(&["show", &first, "--json"]);
    assert_eq!(shown.status, "closed");
    peer.disconnect();
}

#[test]
fn first_progress_cannot_claim_an_offer_moved_to_backlog() {
    use docket_core::column::{Actor, Change, Event, Run};
    let machine = Machine::new();
    let ticket = machine.ticket("Put aside before pickup");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    let aside = move_card(
        &machine,
        &ticket,
        Change {
            cause: Event::PutAside,
            actor: Actor::Owner,
            run: Run::Idle,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    );
    assert_eq!(aside.column(), Column::Backlog);
    peer.send(&progress(run));
    let refusal = peer.next();
    let FromDocket::Refusal {
        code: RefusalCode::OutOfDate,
        message,
        ..
    } = refusal
    else {
        panic!("{refusal:?}")
    };
    assert!(
        message.contains("Ready") || message.contains("card"),
        "{message}"
    );
    peer.apply(&finish(run, "f1", FinishOutcome::Failed, None), "f1");
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert_ne!(shown.status, "in_progress");
    assert!(shown.foreman.is_none());
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0);
    peer.disconnect();
}

#[test]
fn a_missing_checkout_pin_is_reported_only_to_foreman() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Missing base ref");
    git(
        &machine.root,
        &["update-ref", "-d", "refs/remotes/origin/main"],
    );
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let reply = peer.next();
    let FromDocket::Refusal {
        code: RefusalCode::Unavailable,
        message,
        ..
    } = reply
    else {
        panic!("{reply:?}")
    };
    assert!(message.contains(&ticket), "{message}");
    assert!(message.contains("branch"), "{message}");
    peer.send(&progress("no-offer"));
    peer.refused(RefusalCode::UnknownRun);
    assert_eq!(machine.messages(), "");
    peer.disconnect();
}

#[test]
fn a_disconnected_run_can_be_ended_for_a_manual_fix_round() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Take over by hand");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (_, run, _, _) = start(&offer);
    // Leave the start unacknowledged so reconnect would otherwise replay it.
    peer.apply(&progress(run), "p1");
    peer.disconnect();
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);

    let args = ["slot", "ask", &ticket, "fix_round", "--json"];
    let refused = machine.command(&args).output().expect("ask while open");
    assert!(!refused.status.success(), "{refused:?}");
    assert!(
        std::str::from_utf8(&refused.stdout)
            .expect("slot refusal text")
            .contains("already running"),
        "{refused:?}"
    );

    let end = ["connect", "end", &ticket, "--reason", "Foreman retired"];
    let denied = machine
        .command(&end)
        .output()
        .expect("end from an unlabelled terminal");
    assert!(!denied.status.success(), "{denied:?}");
    assert!(
        std::str::from_utf8(&denied.stderr)
            .expect("role refusal text")
            .contains("live owner or coordinator")
    );
    let ended = machine
        .command(&end)
        .env("HC_TERMINAL_ID", "t42")
        .output()
        .expect("end the run");
    assert!(ended.status.success(), "{ended:?}");
    let ledger: RunLedger = serde_json::from_slice(
        &fs::read(machine.home.join(".local/share/docket/connect-runs.json"))
            .expect("saved ledger"),
    )
    .expect("ledger JSON");
    let receipt = &ledger.runs.get(run).expect("ended run on disk").finished;
    assert_eq!(receipt.ended_by, "coordinator t42");
    assert_eq!(receipt.summary, "Foreman retired");
    assert_eq!(receipt.outcome, FinishOutcome::Stopped);
    assert_eq!(card(&machine, &ticket).column(), Column::InProgress);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), []);
    assert!(matches!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    peer.disconnect();
    machine.exec(&args);
}

#[test]
fn a_connected_run_cannot_be_ended_by_hand() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Leave a connected offer alone");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (_, run, _, _) = start(&offer);

    let refused = machine
        .command(&["connect", "end", &ticket, "--reason", "Take over"])
        .env("HC_TERMINAL_ID", "t42")
        .output()
        .expect("attempt to end while connected");
    assert!(!refused.status.success(), "{refused:?}");
    assert!(
        std::str::from_utf8(&refused.stderr)
            .expect("connection refusal text")
            .contains("unless disconnected")
    );
    peer.apply(&progress(run), "p1");
    peer.disconnect();
    let ended = machine
        .command(&["connect", "end", &ticket, "--reason", "Take over"])
        .env("HC_TERMINAL_ID", "t42")
        .output()
        .expect("end after disconnect");
    assert!(ended.status.success(), "{ended:?}");
    machine.exec(&["slot", "ask", &ticket, "fix_round", "--json"]);
}

#[test]
fn an_owner_stop_replays_and_holds_its_slot_until_finish() {
    let machine = Machine::new();
    let first = machine.ticket("Stop this");
    let next = machine.ticket("Next");
    schedule_card(&machine, &first);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    let stop_instruction: HasId = machine.read(&[
        "instruction",
        "new",
        &first,
        "--stop",
        "--round",
        "1",
        "--terminal",
        "t42",
        "--text",
        "Wait here",
        "--json",
    ]);
    let wait_target = format!("instruction:{}", stop_instruction.id);
    machine.exec(&[
        "column",
        "wait",
        &first,
        "--waits-on",
        &wait_target,
        "--reason",
        "Wait here",
    ]);
    let stop = peer.next();
    let FromDocket::Stop {
        id,
        run: stopped,
        reason,
    } = &stop
    else {
        panic!("{stop:?}")
    };
    assert_eq!((stopped.as_str(), reason.as_str()), (run, "Wait here"));
    drop(peer);

    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    assert_eq!(capacity.granted.len(), 0);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Stopping));
    assert_eq!(peer.next(), stop);
    peer.send(&FromForeman::Refusal {
        id: Some(id.clone()),
        line: None,
        reason: DeliveryRefusalReason::Schema,
    });
    peer.disconnect();
    let shown: Shown = machine.read(&["show", &first, "--json"]);
    let view = shown.foreman.expect("stopping run");
    assert_eq!(view.state, "stopping");
    assert_eq!(view.refusal.expect("diagnostic").reason, "schema");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Stopping));
    peer.send(&progress(run));
    peer.refused(RefusalCode::OutOfDate);
    peer.apply(&finish(run, "f1", FinishOutcome::Stopped, None), "f1");
    let ticket: Shown = machine.read(&["show", &first, "--json"]);
    assert_ne!(ticket.status, "closed");
    assert_eq!(
        card(&machine, &first).wait_target(),
        Some(wait_target.as_str())
    );
    schedule_card(&machine, &next);
    let offer = peer.next();
    let (id, next_run, ticket, _) = start(&offer);
    assert_eq!(ticket, next);
    peer.ack(id);
    peer.apply(&progress_with_id(next_run, "p2"), "p2");
    peer.apply(&finish(next_run, "f2", FinishOutcome::Failed, None), "f2");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0);
    assert_eq!(capacity.granted.len(), 0);
    clear_is_refused(&machine, &first);
    finish_stop_instruction(&machine, &first, &stop_instruction.id);
    assert_eq!(card(&machine, &first).wait_target(), None);
    let restarted = peer.next();
    let (_, resumed_run, ticket, _) = start(&restarted);
    assert_eq!(ticket, first);
    assert_ne!(resumed_run, run);
    peer.disconnect();
}

#[test]
fn resuming_a_stop_does_not_offer_a_second_run_before_finish() {
    let machine = Machine::new();
    let first = machine.ticket("Stop this");
    schedule_card(&machine, &first);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, _, _) = start(&offer);
    peer.ack(id);
    let stop: HasId = machine.read(&[
        "instruction",
        "new",
        &first,
        "--stop",
        "--round",
        "1",
        "--terminal",
        "t42",
        "--text",
        "Wait here",
        "--json",
    ]);
    machine.exec(&[
        "column",
        "wait",
        &first,
        "--waits-on",
        &format!("instruction:{}", stop.id),
        "--reason",
        "Wait here",
    ]);
    let FromDocket::Stop { id, .. } = peer.next() else {
        panic!("expected Stop");
    };
    peer.ack(&id);
    finish_stop_instruction(&machine, &first, &stop.id);
    assert_eq!(card(&machine, &first).wait_target(), None);
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    assert!(capacity.granted.is_empty());
    peer.disconnect();
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first, RunState::Stopping));
    assert!(matches!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    peer.apply(&finish(run, "f1", FinishOutcome::Stopped, None), "f1");
    let offer = peer.next();
    assert_eq!(start(&offer).2, first);
    assert_ne!(start(&offer).1, run);
    peer.disconnect();
}

fn clear_is_refused(machine: &Machine, ticket: &str) {
    let denied = machine
        .command(&["column", "clear", ticket])
        .output()
        .unwrap();
    assert!(!denied.status.success(), "{denied:?}");
}

fn finish_stop_instruction(machine: &Machine, ticket: &str, instruction: &str) {
    for state in ["acting", "done"] {
        machine.exec(&[
            "instruction",
            "stop",
            ticket,
            instruction,
            state,
            "--evidence",
            "Foreman stopped",
        ]);
    }
    let resume: HasId = machine.read(&["instruction", "resume", ticket, "--json"]);
    for state in ["acting", "done"] {
        machine.exec(&[
            "instruction",
            "outcome",
            ticket,
            &resume.id,
            state,
            "--evidence",
            "Owner resumed",
        ]);
    }
}

fn stop_legacy_self_build(machine: &Machine) -> (String, String) {
    machine.coordinator();
    let ticket = machine.ticket("Resume a stopped legacy build with no terminal");
    schedule_card(machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    machine.exec(&["slot", "self", &ticket]);
    let stop: HasId = machine.read(&[
        "instruction",
        "new",
        &ticket,
        "--stop",
        "--round",
        "1",
        "--terminal",
        "t42",
        "--text",
        "Wait here",
        "--json",
    ]);
    machine.exec(&[
        "column",
        "wait",
        &ticket,
        "--waits-on",
        &format!("instruction:{}", stop.id),
        "--reason",
        "Wait here",
    ]);
    (ticket, stop.id)
}

#[test]
fn a_paused_legacy_build_resumes_through_its_coordinator_on_the_first_connect_poll() {
    let machine = Machine::new();
    let (ticket, stop) = stop_legacy_self_build(&machine);
    machine.exec(&["capacity", "--json"]);
    finish_stop_instruction(&machine, &ticket, &stop);
    assert_eq!(card(&machine, &ticket).column(), Column::Ready);
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", machine.root),
    );

    // Connect must recover the legacy resume without a capacity read after clearing the wait.
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    expect_legacy_resume(&machine, &peer, &ticket, Duration::from_secs(8));
    peer.disconnect();
}

#[test]
fn connection_observes_a_legacy_self_build_stop_and_resume_without_a_capacity_read() {
    use docket_core::slots::history::{Event, History};
    let machine = Machine::new();
    let (ticket, stop) = stop_legacy_self_build(&machine);
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", machine.root),
    );
    let history = History::new(&machine.home.join(".local/share/docket"));
    let paused = || {
        history
            .read()
            .expect("legacy history")
            .into_iter()
            .any(|line| line.ticket == ticket && line.event == Event::OwnerPaused)
    };
    assert!(!paused());
    assert_eq!(card(&machine, &ticket).column(), Column::Blocked);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while !paused() {
        assert!(
            std::time::Instant::now() < deadline,
            "Connect did not observe the blocked legacy stop"
        );
        let frame = peer.output.recv_timeout(Duration::from_millis(100));
        assert!(
            matches!(frame, Err(mpsc::RecvTimeoutError::Timeout)),
            "unexpected Foreman frame: {frame:?}"
        );
    }
    finish_stop_instruction(&machine, &ticket, &stop);
    expect_legacy_resume(&machine, &peer, &ticket, Duration::from_secs(22));
    peer.disconnect();
}

fn expect_legacy_resume(machine: &Machine, peer: &Peer, ticket: &str, timeout: Duration) {
    let notice = format!("t42 [docket] Slot granted: {ticket}, resume.");
    let started = std::time::Instant::now();
    while !machine.messages().contains(&notice) {
        assert!(
            started.elapsed() < timeout,
            "missing legacy resume grant notice"
        );
        let frame = peer.output.recv_timeout(Duration::from_millis(100));
        assert!(
            matches!(frame, Err(mpsc::RecvTimeoutError::Timeout)),
            "unexpected Foreman frame: {frame:?}"
        );
    }
    assert_eq!(card(machine, ticket).column(), Column::Ready);
}

#[test]
fn capacity_does_not_send_a_start_notice_for_a_connected_foreman_offer() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Start with foreman");
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    schedule_card(&machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    let offer = peer.next();
    assert_eq!(start(&offer).2, ticket);
    assert!(
        !machine.messages().contains("Slot granted:"),
        "{}",
        machine.messages()
    );
    peer.disconnect();
}

#[test]
fn capacity_sends_a_start_notice_to_the_coordinator_without_foreman() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Start with coordinator");
    schedule_card(&machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    assert!(
        machine
            .messages()
            .contains(&format!("t42 [docket] Slot granted: {ticket}")),
        "{}",
        machine.messages()
    );
}

#[test]
fn a_legacy_fix_round_still_notifies_the_coordinator_with_foreman_connected() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Fix an existing build");
    schedule_card(&machine, &ticket);
    put(&machine.home.join("legacy-build"), &format!("{ticket}\n"));
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    machine.exec(&["slot", "ask", &ticket, "fix_round", "--json"]);
    let messages = machine.messages();
    assert!(
        messages.contains(&format!("t42 [docket] Slot granted: {ticket}, fix round.")),
        "{messages}"
    );
    peer.disconnect();
}

fn legacy_fix_in_review(machine: &Machine) -> String {
    use docket_core::column::{Actor, Change, Event, Run};
    machine.coordinator();
    let ticket = machine.ticket("Fix an existing review");
    schedule_card(machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    machine.exec(&["slot", "self", &ticket]);
    let review = move_card(
        machine,
        &ticket,
        Change {
            cause: Event::HandOff,
            actor: Actor::Worker,
            run: Run::HandedOff,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    );
    assert_eq!(review.column(), Column::Review);
    put(&machine.home.join("legacy-build"), &format!("{ticket}\n"));
    ticket
}

#[test]
fn a_queued_legacy_step_up_in_review_advances_without_any_ready_cards() {
    let machine = Machine::new();
    let step_up = legacy_fix_in_review(&machine);
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n[builds]\nglobal = 0\n", machine.root),
    );
    machine.exec(&["slot", "ask", &step_up, "step_up", "--json"]);
    let review = card(&machine, &step_up);
    assert_eq!(review.column(), Column::Review);
    let notice = format!("t42 [docket] Slot granted: {step_up}, step-up.");
    assert!(!machine.messages().contains(&notice));

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while !machine.messages().contains(&notice) {
        assert!(
            std::time::Instant::now() < deadline,
            "queued step-up stayed in Review without a grant"
        );
        assert!(
            matches!(
                peer.output.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "Foreman should not receive the legacy step-up"
        );
    }
    assert_eq!(card(&machine, &step_up), review);
    peer.disconnect();
}

#[test]
fn a_legacy_finishing_request_keeps_its_route_after_a_wait_clears() {
    let machine = Machine::new();
    let ticket = legacy_fix_in_review(&machine);
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n[builds]\nglobal = 0\n", machine.root),
    );
    machine.exec(&["slot", "ask", &ticket, "step_up", "--json"]);
    machine.exec(&[
        "column",
        "wait",
        &ticket,
        "--reason",
        "Wait for the design owner",
    ]);
    // An old reader sees the card leave the line while blocked.
    machine.exec(&["capacity", "--json"]);
    machine.exec(&["column", "clear", &ticket]);
    fs::remove_file(machine.home.join("legacy-build")).expect("old terminal exits while waiting");
    assert_eq!(card(&machine, &ticket).column(), Column::Ready);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let notice = format!("t42 [docket] Slot granted: {ticket}, step-up.");
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while !machine.messages().contains(&notice) {
        assert!(
            std::time::Instant::now() < deadline,
            "missing legacy step-up grant notice"
        );
        let frame = peer.output.recv_timeout(Duration::from_millis(100));
        assert!(
            matches!(frame, Err(mpsc::RecvTimeoutError::Timeout)),
            "unexpected Foreman frame: {frame:?}"
        );
    }
    peer.disconnect();
}

#[test]
fn a_queued_legacy_fix_gets_its_grant_without_a_capacity_command() {
    let machine = Machine::new();
    let fix = legacy_fix_in_review(&machine);
    let occupying = machine.ticket("Keep the old slot occupied");
    schedule_card(&machine, &occupying);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, ticket, _) = start(&offer);
    assert_eq!(ticket, occupying);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    let notice = format!("t42 [docket] Slot granted: {fix}, fix round.");
    machine.exec(&["slot", "ask", &fix, "fix_round", "--json"]);
    assert_eq!(card(&machine, &fix).column(), Column::Ready);
    assert!(!machine.messages().contains(&notice));
    machine.forge();
    put(
        &machine.home.join("docket/config.toml"),
        &format!(
            "repos = [{:?}]\ncollision_enforce = ['demo']\n",
            machine.root
        ),
    );

    peer.disconnect();
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &occupying, RunState::Working));
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while !machine.messages().contains(&notice) {
        assert!(
            std::time::Instant::now() < deadline,
            "missing legacy fix grant notice"
        );
        assert!(
            matches!(
                peer.output.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "Foreman should not receive the legacy fix"
        );
    }
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    let [grant] = capacity.granted.as_slice() else {
        panic!("one legacy fix grant")
    };
    assert_eq!(grant.ticket, fix);
    machine.exec(&[
        "slot",
        "redeem",
        &fix,
        "fix_round",
        &grant.id.to_string(),
        "--json",
    ]);
    peer.disconnect();
}

#[test]
fn a_queued_legacy_fix_is_not_offered_to_foreman_when_its_terminal_exits() {
    let machine = Machine::new();
    let fix = legacy_fix_in_review(&machine);
    machine.exec(&["slot", "ask", &fix, "fix_round", "--json"]);
    assert_eq!(card(&machine, &fix).column(), Column::Ready);
    assert!(
        machine
            .messages()
            .contains(&format!("t42 [docket] Slot granted: {fix}, fix round."))
    );
    fs::remove_file(machine.home.join("legacy-build")).expect("legacy terminal exits");
    let ready = machine.ticket("An unrelated new card");
    schedule_card(&machine, &ready);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, _, ticket, _) = start(&offer);
    assert_eq!(ticket, ready);
    peer.ack(id);
    assert!(
        matches!(
            peer.output.recv_timeout(Duration::from_secs(3)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "Foreman should not receive the legacy fix"
    );
    peer.disconnect();
}

#[test]
fn a_disconnect_warns_the_coordinator_about_an_unclaimed_offer() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Disconnect before claiming");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (_, run, _, _) = start(&offer);
    peer.disconnect();
    assert!(
        machine.messages().contains(&format!(
            "t42 [docket] Foreman disconnected before claiming {ticket}"
        )),
        "{}",
        machine.messages()
    );
    // Disconnect is not a release: Foreman may still reconnect with this run.
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Offered));
    assert_eq!(peer.next(), offer);
    peer.disconnect();
}

#[test]
fn a_refused_offer_warns_the_coordinator_once() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Refuse before claiming");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, _, _, _) = start(&offer);
    let refusal = FromForeman::Refusal {
        id: Some(id.into()),
        line: None,
        reason: DeliveryRefusalReason::Schema,
    };
    peer.send(&refusal);
    peer.send(&refusal);
    peer.disconnect();
    let messages = machine.messages();
    assert!(
        messages.contains(&format!("t42 [docket] Foreman refused to start {ticket}")),
        "{messages}"
    );
    assert_eq!(messages.lines().count(), 1, "{messages}");
    let blocked = card(&machine, &ticket);
    assert_eq!(blocked.column(), Column::Blocked);
    assert_eq!(
        blocked.public_reason(),
        Some("Foreman refused the launch. Check the connection before retrying.")
    );
    machine.exec(&["column", "clear", &ticket]);
    assert_eq!(card(&machine, &ticket).column(), Column::Ready);
}

#[test]
fn offering_work_asks_github_nothing() {
    let machine = Machine::new();
    machine.forge();
    put(
        &machine.home.join("docket/config.toml"),
        &format!(
            "repos = [{:?}]\ncollision_enforce = ['demo']\n",
            machine.root,
        ),
    );
    let ticket = machine.ticket("Start without the forge");
    schedule_card(&machine, &ticket);
    let calls = machine.home.join("gh-calls");
    if calls.exists() {
        fs::remove_file(&calls).expect("forget the setup's reads");
    }
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    assert_eq!(start(&peer.next()).2, ticket);
    peer.disconnect();
    assert!(!calls.exists(), "{:?}", fs::read_to_string(&calls));
}

#[test]
fn a_redeemed_legacy_launch_is_not_offered_even_before_its_terminal_exists() {
    let machine = Machine::new();
    let launching = machine.ticket("Already redeemed by the legacy launcher");
    schedule_card(&machine, &launching);
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    let [grant] = capacity.granted.as_slice() else {
        panic!("one legacy grant")
    };
    machine.exec(&[
        "slot",
        "redeem",
        &launching,
        "new",
        &grant.id.to_string(),
        "--json",
    ]);
    let ready = machine.ticket("Ready for Foreman");
    schedule_card(&machine, &ready);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, _, ticket, _) = start(&offer);
    assert_eq!(ticket, ready);
    peer.ack(id);
    assert!(matches!(
        peer.output.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    peer.disconnect();
}

#[test]
fn connection_observes_an_ordinary_redeemed_launch_without_granting_new_work() {
    let machine = Machine::new();
    let ticket = machine.ticket("Already redeemed by the legacy launcher");
    schedule_card(&machine, &ticket);
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    let [grant] = capacity.granted.as_slice() else {
        panic!("one legacy grant")
    };
    machine.exec(&[
        "slot",
        "redeem",
        &ticket,
        "new",
        &grant.id.to_string(),
        "--json",
    ]);
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{:?}]\n", machine.root),
    );
    machine.legacy_terminal(&ticket, Some(grant.id), "working", 1);
    let ready = machine.ticket("An unrelated new card");
    schedule_card(&machine, &ready);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, _, offered, _) = start(&offer);
    assert_eq!(offered, ready);
    peer.ack(id);
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while card(&machine, &ticket).column() != Column::InProgress {
        assert!(
            std::time::Instant::now() < deadline,
            "redeemed launch stayed in Ready"
        );
        assert!(matches!(
            peer.output.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
    }
    let history =
        docket_core::slots::history::History::new(&machine.home.join(".local/share/docket"));
    assert!(
        history
            .read()
            .expect("legacy history")
            .iter()
            .all(|line| line.ticket != ready
                || line.event != docket_core::slots::history::Event::Granted)
    );
    peer.disconnect();
}

#[test]
fn a_labelled_legacy_build_is_not_offered_after_its_terminal_exits_between_scans() {
    check_legacy_pickup_between_scans(LegacyGrant::None);
}

#[test]
fn an_unused_grant_does_not_hide_a_legacy_pickup_observed_between_scans() {
    check_legacy_pickup_between_scans(LegacyGrant::Unused);
}

#[test]
fn a_redeemed_legacy_launch_starts_even_if_its_terminal_exits_between_scans() {
    check_legacy_pickup_between_scans(LegacyGrant::Redeemed);
}

#[test]
fn a_matching_redeemed_startup_is_recorded_even_if_its_terminal_exits_between_scans() {
    check_legacy_pickup_between_scans(LegacyGrant::Startup);
}

#[test]
fn a_legacy_pickup_receipt_repairs_the_same_ready_move_after_reconnect() {
    check_legacy_pickup_between_scans(LegacyGrant::LostPickup);
}

#[test]
fn a_working_terminal_without_the_launch_id_does_not_claim_a_redeemed_card() {
    check_legacy_pickup_between_scans(LegacyGrant::MissingLaunchId);
}

#[derive(Clone, Copy)]
enum LegacyGrant {
    None,
    Unused,
    Redeemed,
    Startup,
    LostPickup,
    MissingLaunchId,
}

fn check_legacy_pickup_between_scans(route: LegacyGrant) {
    use docket_core::slots::history::{Event, History};
    let machine = Machine::new();
    let legacy = machine.ticket("Already working in a labelled terminal");
    let original = schedule_card(&machine, &legacy);
    let launch = if matches!(route, LegacyGrant::None) {
        None
    } else {
        let capacity: Capacity = machine.read(&["capacity", "--json"]);
        let [grant] = capacity.granted.as_slice() else {
            panic!("one unused grant")
        };
        assert_eq!(grant.ticket, legacy);
        if matches!(
            route,
            LegacyGrant::Redeemed
                | LegacyGrant::Startup
                | LegacyGrant::LostPickup
                | LegacyGrant::MissingLaunchId
        ) {
            machine.exec(&[
                "slot",
                "redeem",
                &legacy,
                "new",
                &grant.id.to_string(),
                "--json",
            ]);
            Some(grant.id)
        } else {
            None
        }
    };
    let witness = launch.filter(|_| !matches!(route, LegacyGrant::MissingLaunchId));
    let (state, turn) = if matches!(route, LegacyGrant::Startup) {
        ("idle", 0)
    } else {
        ("working", 1)
    };
    machine.legacy_terminal(&legacy, witness, state, turn);
    put(&machine.home.join("legacy-one-scan"), "");
    let ready = machine.ticket("Ready while the legacy terminal is live");
    schedule_card(&machine, &ready);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, ticket, _) = start(&offer);
    assert_eq!(ticket, ready);
    peer.ack(id);
    peer.disconnect();

    // The terminal appeared in the first scan and was gone before the next read.
    assert!(machine.home.join("legacy-first-scan").is_file());
    let history = History::new(&machine.home.join(".local/share/docket"));
    let started = history
        .read()
        .expect("legacy history")
        .into_iter()
        .find(|line| line.ticket == legacy && line.event == Event::Started);
    let expected = if matches!(route, LegacyGrant::MissingLaunchId) {
        assert!(
            started.is_none(),
            "a redemption still requires matching launch proof"
        );
        Column::Ready
    } else {
        let started = started.expect("recorded the first scan as a legacy start");
        assert_eq!(started.scheduled_at, Some(original.at()));
        if let Some(launch) = launch {
            assert_eq!(started.grant_id, Some(launch));
            assert!(!started.ungranted);
        }
        Column::InProgress
    };
    if matches!(route, LegacyGrant::LostPickup) {
        // Simulate an interrupted Board write after the Started receipt was saved.
        put(
            &machine.root.join(format!("tickets/{legacy}.column.json")),
            &serde_json::to_string(&original).expect("original Ready revision"),
        );
    }
    let next = machine.ticket("Ready after the legacy terminal exits");
    schedule_card(&machine, &next);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ready, RunState::Offered));
    let offer = peer.next();
    let (id, _, ticket, _) = start(&offer);
    assert_eq!(ticket, next, "the legacy card must not be offered again");
    peer.ack(id);
    assert!(
        matches!(
            peer.output.recv_timeout(Duration::from_secs(3)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ),
        "the legacy card must not be offered again"
    );
    assert_eq!(card(&machine, &legacy).column(), expected);
    peer.disconnect();
    if matches!(route, LegacyGrant::LostPickup) {
        expect_offer_after_reschedule(&machine, &legacy);
    }
}

fn expect_offer_after_reschedule(machine: &Machine, ticket: &str) {
    use docket_core::column::{Actor, Change, Event, Run};
    for cause in [Event::PutAside, Event::Schedule] {
        move_card(
            machine,
            ticket,
            Change {
                cause,
                actor: Actor::Owner,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        );
    }
    let mut peer = machine.session();
    assert_eq!(
        peer.hello(&[]).len(),
        2,
        "only the unrelated runs survived the restart"
    );
    assert_eq!(start(&peer.next()).2, ticket);
    peer.disconnect();
}

#[test]
fn a_blocker_saved_during_the_herdr_scan_prevents_the_offer_until_it_closes() {
    let machine = Machine::new();
    let ticket = machine.ticket("Ready before getting a blocker");
    let blocker = machine.ticket("Open blocker");
    let unrelated = machine.ticket("Still ready after the scan");
    schedule_card(&machine, &ticket);
    schedule_card(&machine, &unrelated);
    super::executable::install(
        &machine.home.join("bin/hc"),
        &format!(
            r#"#!/bin/sh
[ "$1" = ls ] || exit 1
if [ ! -f "$HOME/dep-added" ]; then
    (cd '{root}' && '{docket}' dep add '{ticket}' '{blocker}') >&2 || exit 1
    : > "$HOME/dep-added"
fi
printf '%s\n' '{{"terminals":[]}}'
"#,
            root = machine.root.display(),
            docket = env!("CARGO_BIN_EXE_docket")
        ),
        0o700,
    );
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, offered, _) = start(&offer);
    assert!(machine.home.join("dep-added").is_file());
    assert_eq!(
        offered, unrelated,
        "the blocker must prevent the first offer"
    );
    peer.ack(id);
    let frame = peer.output.recv_timeout(Duration::from_secs(3));
    assert!(
        matches!(frame, Err(mpsc::RecvTimeoutError::Timeout)),
        "unexpected offer while blocked: {frame:?}"
    );
    peer.disconnect();

    machine.exec(&["close", &blocker, "--reason", "Blocker done"]);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &unrelated, RunState::Offered));
    assert_eq!(start(&peer.next()).2, ticket);
    peer.disconnect();
}

#[test]
fn an_offered_grant_cannot_be_redeemed_by_the_legacy_route() {
    let machine = Machine::new();
    machine.forge();
    put(
        &machine.home.join("docket/config.toml"),
        &format!(
            "repos = [{:?}]\ncollision_enforce = ['demo']\n[builds]\nglobal = 2\n",
            machine.root.display().to_string()
        ),
    );
    let body = super::fixtures::proposal()
        .replace("## Touches\n", "## Touches\nPaths:\n- `shared.rs`\n\n");
    let first: HasId =
        machine.read(&["new", "First", "--body", &body, "--priority", "0", "--json"]);
    let second: HasId = machine.read(&[
        "new",
        "Second",
        "--body",
        &body,
        "--priority",
        "1",
        "--json",
    ]);
    schedule_card(&machine, &first.id);
    let previous: Capacity = machine.read(&["capacity", "--json"]);
    let [grant] = previous.granted.as_slice() else {
        panic!("one grant for both overlapping tickets")
    };
    assert_eq!(grant.ticket, first.id);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offer = peer.next();
    let (id, run, ticket, _) = start(&offer);
    assert_eq!(ticket, first.id);
    drop(peer);

    let history = machine.home.join(".local/share/docket/wait-history.jsonl");
    let before = fs::read(&history).expect("grant history");
    let preview: TicketState = machine.read(&["ticket-state", "--json"]);
    assert_eq!(fs::read(&history).expect("unchanged grant history"), before);
    let row = preview
        .projects
        .into_iter()
        .flat_map(|project| project.tickets)
        .find(|row| row.id == first.id)
        .expect("offered ticket in state report");
    assert!(
        row.deck.as_ref().is_none_or(|deck| deck.kind == "unranked"),
        "the passive preview must not re-offer the consumed grant: {:?}",
        row.deck
    );

    let old_launcher = machine
        .command(&[
            "slot",
            "redeem",
            &first.id,
            "new",
            &grant.id.to_string(),
            "--json",
        ])
        .output()
        .expect("legacy redemption");
    assert!(!old_launcher.status.success(), "{old_launcher:?}");
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 1);
    assert_eq!(capacity.granted.len(), 0);

    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &first.id, RunState::Offered));
    assert_eq!(peer.next(), offer);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    peer.apply(&finish(run, "f1", FinishOutcome::Done, None), "f1");
    schedule_card(&machine, &second.id);
    let next = peer.next();
    assert_eq!(start(&next).2, second.id);
    peer.disconnect();
}

#[test]
fn pictures_use_the_existing_design_question_and_owner_pick() {
    let machine = Machine::new();
    put(
        &machine.root.join("docket.toml"),
        "prefix = 'demo'\nlocal_design_pictures = true\n",
    );
    git(&machine.root, &["add", "docket.toml"]);
    git(
        &machine.root,
        &["commit", "-m", "Use local design pictures"],
    );
    let ticket = machine.ticket("Pick a badge");
    let before = format!("builds/{ticket}/evidence/before.png");
    let after = format!("builds/{ticket}/evidence/blue.png");
    put(&machine.root.join(&before), "fixture");
    put(&machine.root.join(&after), "fixture");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    let ask = FromForeman::Ask {
        id: "pics".into(),
        run: run.into(),
        ask: "badge".into(),
        request: Request::Pictures(Pictures {
            question: Question {
                title: "Badge".into(),
                text: "Which badge?".into(),
                options: vec!["Blue".into(), "Neither".into()],
                evidence: vec![before.clone(), after.clone()],
                recommendation: None,
            },
            design_options: BTreeMap::from([
                (
                    "Blue".into(),
                    BTreeMap::from([(
                        "badge".into(),
                        Picture {
                            before: Some(before),
                            after,
                        },
                    )]),
                ),
                ("Neither".into(), BTreeMap::new()),
            ]),
        }),
    };
    peer.apply(&ask, "pics");
    let [question]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    machine.exec(&[
        "question",
        "answer",
        &question.id,
        "--owner",
        "--pick",
        "Blue",
    ]);
    let answer = peer.next();
    let FromDocket::Answer {
        id,
        outcome,
        option,
        ..
    } = answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (outcome, option.as_deref()),
        (AnswerOutcome::Answered, Some("Blue"))
    );
    peer.ack(&id);
    peer.disconnect();
}

fn progress_with_id(run: &str, id: &str) -> FromForeman {
    FromForeman::Progress {
        id: id.into(),
        run: run.into(),
        stage: vec!["build".into()],
        note: "Working".into(),
    }
}

fn merge(run: &str, id: &str, head: &str) -> FromForeman {
    FromForeman::Ask {
        id: id.into(),
        run: run.into(),
        ask: id.into(),
        request: Request::Merge(Merge {
            pull: PULL.into(),
            commit: head.into(),
            checks: Vec::new(),
            records: false,
        }),
    }
}

#[test]
fn an_approved_head_merged_outside_the_run_can_finish_without_new_permission() {
    let machine = Machine::new();
    let ticket = machine.ticket("External merge");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    machine.forge();
    machine.pull(&ticket, NEW_HEAD, "MERGED");
    machine.approve(OLD_HEAD);
    peer.apply(&merge(run, "m1", NEW_HEAD), "m1");
    let stale = peer.next();
    let FromDocket::Answer {
        id,
        outcome: AnswerOutcome::OutOfDate,
        ..
    } = stale
    else {
        panic!("{stale:?}")
    };
    peer.ack(&id);
    peer.send(&finish(run, "f1", FinishOutcome::Merged, Some(NEW_HEAD)));
    peer.refused(RefusalCode::NotAllowed);
    machine.approve(NEW_HEAD);
    peer.apply(&merge(run, "m2", NEW_HEAD), "m2");
    let answer = peer.next();
    let FromDocket::Answer {
        id,
        outcome,
        commit,
        ..
    } = answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (outcome, commit.as_deref()),
        (AnswerOutcome::Merged, Some(NEW_HEAD))
    );
    drop(peer);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    assert!(
        matches!(peer.next(), FromDocket::Answer { id: replayed, outcome: AnswerOutcome::Merged, .. } if replayed == id)
    );
    peer.ack(&id);
    peer.apply(
        &finish(run, "f2", FinishOutcome::Merged, Some(NEW_HEAD)),
        "f2",
    );
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert_eq!(shown.status, "closed");
    peer.disconnect();
}

#[test]
fn asking_for_more_evidence_signals_the_run_instead_of_leaving_it_waiting() {
    let machine = Machine::new();
    let ticket = machine.ticket("Ask the owner");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    let ask = FromForeman::Ask {
        id: "q1".into(),
        run: run.into(),
        ask: "source".into(),
        request: Request::Question(Question {
            title: "Source".into(),
            text: "Which source?".into(),
            options: vec![],
            evidence: vec![],
            recommendation: None,
        }),
    };
    peer.apply(&ask, "q1");
    let [question]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    machine.exec(&[
        "question",
        "answer",
        &question.id,
        "--owner",
        "--needs-evidence",
    ]);
    let answer = peer.next();
    let FromDocket::Answer {
        id, outcome, text, ..
    } = answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (outcome, text.as_deref()),
        (
            AnswerOutcome::Unanswered,
            Some("The owner asked for more evidence.")
        )
    );
    peer.ack(&id);
    peer.apply(&progress_with_id(run, "p2"), "p2");
    peer.disconnect();
}

#[test]
fn a_written_answer_has_no_coordinator_notice_while_the_run_is_disconnected() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Settle wording");
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    schedule_card(&machine, &ticket);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    peer.apply(
        &FromForeman::Ask {
            id: "q1".into(),
            run: run.into(),
            ask: "words".into(),
            request: Request::Question(Question {
                title: "Wording".into(),
                text: "What should the button say?".into(),
                options: vec![],
                evidence: vec![],
                recommendation: None,
            }),
        },
        "q1",
    );
    let [question]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    drop(peer);
    machine.exec(&[
        "question",
        "answer",
        &question.id,
        "--owner",
        "Show one count.",
    ]);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    let answer = peer.next();
    let FromDocket::Answer {
        id, outcome, text, ..
    } = answer
    else {
        panic!("{answer:?}");
    };
    assert_eq!(
        (outcome, text.as_deref()),
        (AnswerOutcome::Answered, Some("Show one count."))
    );
    peer.ack(&id);
    peer.apply(&progress_with_id(run, "p2"), "p2");
    assert_eq!(machine.messages(), "");
}

#[test]
fn setting_a_question_aside_survives_reconnect_without_authorizing_merge() {
    let machine = Machine::new();
    machine.coordinator();
    let ticket = machine.ticket("Set a question aside");
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    schedule_card(&machine, &ticket);
    machine.exec(&["capacity", "--json"]);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    peer.apply(
        &FromForeman::Ask {
            id: "q1".into(),
            run: run.into(),
            ask: "words".into(),
            request: Request::Question(Question {
                title: "Wording".into(),
                text: "What should the button say?".into(),
                options: vec![],
                evidence: vec![],
                recommendation: None,
            }),
        },
        "q1",
    );
    let [question]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    drop(peer);
    machine.exec(&["question", "answer", &question.id, "--owner", "--not-now"]);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    let answer = peer.next();
    let FromDocket::Answer { id, .. } = &answer else {
        panic!("{answer:?}");
    };
    assert_eq!(
        answer,
        FromDocket::Answer {
            id: id.clone(),
            run: run.into(),
            ask: "words".into(),
            outcome: AnswerOutcome::Unanswered,
            text: Some("The owner set the question aside.".into()),
            option: None,
            commit: None,
        }
    );
    drop(peer);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    assert_eq!(peer.next(), answer);
    peer.ack(id);
    machine.forge();
    machine.pull(&ticket, OLD_HEAD, "MERGED");
    peer.send(&finish(run, "f1", FinishOutcome::Merged, Some(OLD_HEAD)));
    peer.refused(RefusalCode::NotAllowed);
    peer.apply(&progress_with_id(run, "p2"), "p2");
    drop(peer);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Working));
    peer.apply(&progress_with_id(run, "p3"), "p3");
    assert_eq!(machine.messages(), "");
}

#[test]
fn a_sent_back_reply_replays_with_the_owner_comment_and_failed_check() {
    sent_back_reply(
        r#""sender":"the owner","reason":"Please fix the smoke test.""#,
        "Sent back by the owner: Please fix the smoke test.\nChecks failed: smoke",
        false,
    );
}

#[test]
fn an_automatic_send_back_reports_its_rule_even_after_the_head_moves() {
    sent_back_reply(
        r#""automatic":"Before picture exceeds the size limit.""#,
        "Sent back automatically: Before picture exceeds the size limit.\nChecks failed: smoke",
        true,
    );
}

fn sent_back_reply(metadata: &str, expected: &str, move_head: bool) {
    let machine = Machine::new();
    let ticket = machine.ticket("Fix a sent-back pull");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    machine.forge();
    machine.pull(&ticket, OLD_HEAD, "OPEN");
    peer.apply(&merge(run, "merge-old", OLD_HEAD), "merge-old");
    let connected = (!move_head).then_some(peer);
    let dir = machine
        .home
        .join(".local/share/docket/sent-back/demo/app/42");
    let at = "2026-12-29T15:00:00Z";
    put(
        &dir.join(format!("{OLD_HEAD}.receipt-v1")),
        &format!(r#"{{"pull":"{PULL}","head":"{OLD_HEAD}","at":"{at}",{metadata}}}"#),
    );
    put(
        &dir.join(format!("{OLD_HEAD}.json")),
        &format!(
            r#"{{"pull":"{PULL}","head":"{OLD_HEAD}","at":"{at}","conflicts_with":null,"checks":[{{"name":"smoke","conclusion":"FAILURE","link":null}}],"delivery":"unknown"}}"#
        ),
    );
    let peer = connected.unwrap_or_else(|| {
        machine.pull(&ticket, NEW_HEAD, "OPEN");
        let mut peer = machine.session();
        assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
        peer
    });
    let answer = peer.next();
    let FromDocket::Answer { id, .. } = &answer else {
        panic!("{answer:?}");
    };
    assert_eq!(
        answer,
        FromDocket::Answer {
            id: id.clone(),
            run: run.into(),
            ask: "merge-old".into(),
            outcome: AnswerOutcome::Unanswered,
            text: Some(expected.into()),
            option: None,
            commit: Some(OLD_HEAD.into()),
        }
    );
    drop(peer);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Waiting));
    assert_eq!(peer.next(), answer);
    peer.ack(id);
    machine.pull(&ticket, OLD_HEAD, "MERGED");
    peer.send(&finish(run, "f1", FinishOutcome::Merged, Some(OLD_HEAD)));
    peer.refused(RefusalCode::NotAllowed);
    drop(peer);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[run]), open(run, &ticket, RunState::Working));
    machine.pull(&ticket, NEW_HEAD, "OPEN");
    machine.approve(NEW_HEAD);
    peer.apply(&merge(run, "merge-fix", NEW_HEAD), "merge-fix");
    assert!(
        matches!(peer.next(), FromDocket::Answer { ask, outcome: AnswerOutcome::Approved, commit: Some(head), .. } if ask == "merge-fix" && head == NEW_HEAD)
    );
}

#[test]
fn a_push_after_approval_needs_a_new_pinned_answer_before_finish() {
    merge_and_finish();
}

fn configure_project_type(machine: &Machine, kind: &str) {
    let skills = machine.home.join("skills");
    fs::create_dir(&skills).unwrap();
    git(&skills, &["init", "--initial-branch=main", "--quiet"]);
    git(
        &skills,
        &[
            "remote",
            "add",
            "origin",
            "git@github.com:rpmessner/skills.git",
        ],
    );
    put(
        &skills.join("factory/factory.yaml"),
        "x-house:\n  merge-types:\n    protectedPaths: [factory/, .agents/closeout.toml]\n    types:\n      personal: {owner_approve: false, review: true, gate: full}\n      prototyping: {owner_approve: false, review: false, gate: builds-and-tests}\n",
    );
    git(&skills, &["add", "factory/factory.yaml"]);
    git(&skills, &["commit", "-m", "Factory"]);
    git(&skills, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        &skills,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    let root = &machine.root;
    put(
        &machine.home.join("docket/config.toml"),
        &format!("repos = [{root:?}, {skills:?}]\n[builds]\nglobal = 1\n"),
    );
    put(
        &machine.home.join("docket/projects.toml"),
        &format!("[[repos]]\nkey = 'demo'\npath = {root:?}\ntype = '{kind}'\n"),
    );
}

fn start_work_pull(machine: &Machine, ticket: &str) -> (Peer, String) {
    schedule_card(machine, ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    machine.forge();
    (peer, run.to_owned())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ForgePull<'a> {
    url: &'a str,
    state: &'a str,
    head_ref_oid: &'a str,
    head_ref_name: &'a str,
    base_ref_name: &'a str,
    base_ref_oid: &'a str,
    body: Option<&'a str>,
    changed_files: Option<u32>,
    status_check_rollup: Vec<ForgeCheck<'a>>,
}

impl<'a> ForgePull<'a> {
    fn open(url: &'a str, head: &'a str, branch: &'a str, base: &'a str) -> Self {
        Self {
            url,
            state: "OPEN",
            head_ref_oid: head,
            head_ref_name: branch,
            base_ref_name: "main",
            base_ref_oid: base,
            body: None,
            changed_files: None,
            status_check_rollup: Vec::new(),
        }
    }

    fn save(&self, path: &Path) {
        put(path, &serde_json::to_string(self).unwrap());
    }
}

fn forge_files<const N: usize>(machine: &Machine, paths: [&str; N]) {
    write_file_page(&machine.home.join("files.json"), paths);
}

fn write_file_page<'a>(path: &Path, paths: impl IntoIterator<Item = &'a str>) {
    #[derive(Serialize)]
    struct Changed<'a> {
        filename: &'a str,
    }
    let files: Vec<_> = paths
        .into_iter()
        .map(|filename| Changed { filename })
        .collect();
    put(path, &serde_json::to_string(&files).unwrap());
}

#[derive(Serialize)]
struct ForgeCheck<'a> {
    name: &'a str,
    status: &'a str,
    conclusion: &'a str,
}

fn typed_pull(machine: &Machine, ticket: &str, body: &str, path: &str) {
    let branch = format!("feat/{ticket}-work");
    let mut pull = ForgePull::open(PULL, NEW_HEAD, &branch, &machine.base);
    pull.body = Some(body);
    pull.changed_files = Some(1);
    pull.save(&machine.home.join("pull.json"));
    forge_files(machine, [path]);
}

fn checked_merge(run: &str, id: &str, commit: &str, checks: &[&str]) -> FromForeman {
    FromForeman::Ask {
        id: id.into(),
        run: run.into(),
        ask: id.into(),
        request: Request::Merge(Merge {
            pull: PULL.into(),
            commit: commit.into(),
            checks: checks.iter().map(|&cmd| cmd.to_owned()).collect(),
            records: false,
        }),
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq)]
struct PullVerdict {
    head: String,
    reason: String,
    approved: bool,
    approved_at: Option<String>,
}

#[test]
fn prototyping_can_use_the_merge_asks_passed_checks_before_the_draft_is_committed() {
    #[derive(Deserialize)]
    struct GateDraft {
        records: [GateEntry; 1],
    }
    #[derive(Deserialize)]
    struct GateEntry {
        head: String,
        result: String,
        commands: Vec<String>,
    }
    let machine = Machine::new();
    configure_project_type(&machine, "prototyping");
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    typed_pull(&machine, &ticket, "**Door:** two-way", "src/app.rs");
    peer.apply(
        &checked_merge(&run, "m1", NEW_HEAD, &["touch must-not-run"]),
        "m1",
    );
    let path = machine
        .root
        .join(format!("builds/{ticket}/gate-results.json"));
    let draft: GateDraft = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let [record] = draft.records;
    assert_eq!(record.head, NEW_HEAD);
    assert_eq!(record.result, "pass");
    assert_eq!(record.commands, ["touch must-not-run"]);
    assert!(!machine.root.join("must-not-run").exists());
    assert!(
        matches!(peer.next(), FromDocket::Answer { outcome: AnswerOutcome::Approved, commit: Some(pin), .. } if pin == NEW_HEAD)
    );
    assert_eq!(card(&machine, &ticket).column(), Column::Review);
    let verdict = machine
        .command(&["pull", "show", PULL, "--json"])
        .output()
        .unwrap();
    let verdict: PullVerdict = serde_json::from_slice(&verdict.stdout).unwrap();
    assert_eq!(verdict.reason, "missing");
    assert!(!verdict.approved);
    peer.disconnect();
}

#[test]
fn check_attestations_keep_gate_and_owner_refusals() {
    for (kind, state, path, body, checks) in [
        (
            "prototyping",
            "missing",
            "src/app.rs",
            "**Door:** two-way",
            &[][..],
        ),
        (
            "prototyping",
            "fail",
            "src/app.rs",
            "**Door:** two-way",
            &[][..],
        ),
        (
            "production",
            "pass",
            "src/app.rs",
            "**Door:** two-way",
            &["test"][..],
        ),
        (
            "personal",
            "pass",
            "src/app.rs",
            "**Door:** two-way",
            &["test"][..],
        ),
        (
            "prototyping",
            "pass",
            "factory/factory.yaml",
            "**Door:** two-way",
            &["test"][..],
        ),
        (
            "prototyping",
            "pass",
            "src/app.rs",
            "**Door:** one-way",
            &["test"][..],
        ),
    ] {
        let machine = Machine::new();
        configure_project_type(&machine, kind);
        let ticket = machine.ticket("Assess code");
        let (mut peer, run) = start_work_pull(&machine, &ticket);
        typed_pull(&machine, &ticket, body, path);
        let draft = format!("builds/{ticket}/gate-results.json");
        if state == "fail" {
            machine.exec(&["pull", "record-gate", PULL, NEW_HEAD, "fail", "test"]);
            git(&machine.root, &["add", &draft]);
            git(&machine.root, &["commit", "-m", "Record failing check"]);
        }
        peer.send(&checked_merge(&run, "m1", NEW_HEAD, checks));
        assert_eq!(
            peer.next(),
            FromDocket::Ack { id: "m1".into() },
            "{kind}/{state}/{path}/{body}"
        );
        let waiting = card(&machine, &ticket);
        assert_eq!(
            waiting.column(),
            Column::Blocked,
            "{kind}/{state}/{path}/{body}"
        );
        let exists = machine.root.join(draft).exists();
        assert_eq!(exists, state != "missing");
        // A queued approved answer would arrive before the refusal to finish.
        peer.send(&finish(&run, "f1", FinishOutcome::Merged, Some(NEW_HEAD)));
        peer.refused(RefusalCode::NotAllowed);
        peer.disconnect();
    }
}

#[test]
fn pull_show_requires_owner_approval_for_the_closeout_declaration() {
    let machine = Machine::new();
    configure_project_type(&machine, "prototyping");
    let ticket = machine.ticket("Change install");
    machine.forge();
    typed_pull(&machine, &ticket, "**Door:** two-way", "src/app.rs");
    machine.exec(&["pull", "record-gate", PULL, NEW_HEAD, "pass", "test"]);
    let draft = format!("builds/{ticket}/gate-results.json");
    git(&machine.root, &["add", &draft]);
    git(&machine.root, &["commit", "-m", "Record passing check"]);
    git(
        &machine.root,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let unprotected: PullVerdict = machine.read(&["pull", "show", PULL, "--json"]);
    assert_eq!(unprotected.reason, "type_prototyping");
    assert!(unprotected.approved);

    typed_pull(
        &machine,
        &ticket,
        "**Door:** two-way",
        ".agents/closeout.toml",
    );
    let protected: PullVerdict = machine.read(&["pull", "show", PULL, "--json"]);
    assert_eq!(protected.reason, "missing");
    assert!(!protected.approved);
    machine.approve(NEW_HEAD);
    let approved: PullVerdict = machine.read(&["pull", "show", PULL, "--json"]);
    assert_eq!(approved.reason, "owner_approved");
    assert!(approved.approved);
}

#[test]
fn checks_at_a_stale_pin_do_not_write_a_draft() {
    let machine = Machine::new();
    configure_project_type(&machine, "prototyping");
    let ticket = machine.ticket("Change head");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    typed_pull(&machine, &ticket, "**Door:** two-way", "src/app.rs");
    peer.apply(&checked_merge(&run, "m1", OLD_HEAD, &["test"]), "m1");
    assert!(matches!(
        peer.next(),
        FromDocket::Answer {
            outcome: AnswerOutcome::OutOfDate,
            ..
        }
    ));
    assert!(
        !machine
            .root
            .join(format!("builds/{ticket}/gate-results.json"))
            .exists()
    );
    peer.disconnect();
}

#[test]
fn a_fresh_attestation_supersedes_a_committed_fail_only_at_the_live_head() {
    let machine = Machine::new();
    configure_project_type(&machine, "prototyping");
    let ticket = machine.ticket("Rerun failed checks");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    typed_pull(&machine, &ticket, "**Door:** two-way", "src/app.rs");
    machine.exec(&["pull", "record-gate", PULL, NEW_HEAD, "fail", "test"]);
    let path = format!("builds/{ticket}/gate-results.json");
    git(&machine.root, &["add", &path]);
    git(&machine.root, &["commit", "-m", "Record failed check"]);
    let recorded = fs::read(machine.root.join(&path)).unwrap();
    peer.apply(&checked_merge(&run, "m1", OLD_HEAD, &["test"]), "m1");
    let FromDocket::Answer {
        id,
        outcome: AnswerOutcome::OutOfDate,
        ..
    } = peer.next()
    else {
        panic!("a pass at the wrong head cannot override a fail");
    };
    peer.ack(&id);
    assert_eq!(fs::read(machine.root.join(&path)).unwrap(), recorded);
    peer.apply(&checked_merge(&run, "m2", NEW_HEAD, &["test"]), "m2");
    assert!(matches!(peer.next(), FromDocket::Answer {
        outcome: AnswerOutcome::Approved, commit: Some(pin), ..
    } if pin == NEW_HEAD));
    assert_eq!(card(&machine, &ticket).column(), Column::Ready);
    peer.disconnect();
}

fn allow_records_merges(machine: &Machine) {
    OpenOptions::new()
        .append(true)
        .open(machine.root.join("docket.toml"))
        .unwrap()
        .write_all(b"\nrecords_merge = true\n")
        .unwrap();
    git(&machine.root, &["add", "docket.toml"]);
    git(&machine.root, &["commit", "-m", "Allow records merges"]);
    git(
        &machine.root,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
}

fn records_pull<'a>(
    head: &'a str,
    branch: &'a str,
    base: &'a str,
    conclusion: &'a str,
) -> ForgePull<'a> {
    let mut pull = ForgePull::open(PULL, head, branch, base);
    pull.changed_files = Some(2);
    pull.status_check_rollup.push(ForgeCheck {
        name: "check",
        status: "COMPLETED",
        conclusion,
    });
    pull
}

fn ask_records(peer: &mut Peer, run: &str, id: &str, pin: &str, expected: AnswerOutcome) {
    peer.apply(
        &FromForeman::Ask {
            id: id.into(),
            run: run.into(),
            ask: id.into(),
            request: Request::Merge(Merge {
                pull: PULL.into(),
                commit: pin.into(),
                checks: Vec::new(),
                records: true,
            }),
        },
        id,
    );
    let FromDocket::Answer {
        id,
        outcome,
        commit,
        ..
    } = peer.next()
    else {
        panic!("expected a records answer");
    };
    assert_eq!((outcome, commit.as_deref()), (expected, Some(pin)));
    peer.ack(&id);
}

fn list_open_work(machine: &Machine, pull: &ForgePull<'_>) {
    #[derive(Serialize)]
    struct Listed<'a> {
        number: u32,
        #[serde(flatten)]
        pull: &'a ForgePull<'a>,
    }
    put(
        &machine.home.join("open-pulls.json"),
        &serde_json::to_string(&[Listed { number: 43, pull }]).unwrap(),
    );
    pull.save(&machine.home.join("work-pull.json"));
}

#[test]
fn a_build_can_ask_the_owner_while_its_pull_is_open() {
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Ask during review");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let branch = format!("feat/{ticket}-work");
    let mut work = ForgePull::open(
        "https://github.com/demo/app/pull/43",
        NEW_HEAD,
        &branch,
        &machine.base,
    );
    let body = format!("## Summary\n\nTickets: {ticket}\n");
    work.body = Some(&body);
    list_open_work(&machine, &work);
    let ask = FromForeman::Ask {
        id: "q1".into(),
        run: run.as_str().into(),
        ask: "words".into(),
        request: Request::Question(Question {
            title: "Wording".into(),
            text: "What should the button say?".into(),
            options: vec![],
            evidence: vec![],
            recommendation: None,
        }),
    };
    peer.apply(&ask, "q1");
    let [_]: [HasId; 1] = machine.read(&["question", "ls", "--json"]);
    peer.disconnect();
}

#[test]
fn a_records_merge_does_not_move_the_card_or_spend_the_work_approval() {
    const WORK_PULL: &str = "https://github.com/demo/app/pull/43";
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let work_branch = format!("feat/{ticket}-work");
    let mut work = ForgePull::open(WORK_PULL, NEW_HEAD, &work_branch, &machine.base);
    work.body = Some("");
    list_open_work(&machine, &work);
    machine.approve_pull(WORK_PULL, NEW_HEAD);
    let verdict = || machine.read::<PullVerdict>(&["pull", "show", WORK_PULL, "--json"]);
    let before_verdict = verdict();
    assert_eq!(before_verdict.reason, "owner_approved");
    assert_eq!(before_verdict.head, NEW_HEAD);
    assert_eq!(
        before_verdict.approved_at.as_deref(),
        Some("2026-12-15T00:00:00Z")
    );
    let before_card = card(&machine, &ticket);
    let pull_path = machine.home.join("pull.json");
    let branch = "chore/demo-other-records";
    let mut pull = records_pull(OLD_HEAD, branch, &machine.base, "SUCCESS");
    let gate_path = "builds/demo-other/gate-results.json";
    forge_files(&machine, [gate_path, "tickets/demo-other.md"]);
    pull.save(&pull_path);
    ask_records(&mut peer, &run, "m1", OLD_HEAD, AnswerOutcome::Approved);
    pull.state = "MERGED";
    pull.save(&pull_path);
    put(
        &machine.root.join(gate_path),
        r#"{"version":1,"records":[]}"#,
    );
    git(&machine.root, &["add", gate_path]);
    git(
        &machine.root,
        &["commit", "-m", "Merge ticket records", "--", gate_path],
    );
    git(
        &machine.root,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    peer.send(&finish(&run, "f1", FinishOutcome::Merged, Some(OLD_HEAD)));
    peer.refused(RefusalCode::NotAllowed);
    assert_eq!(card(&machine, &ticket), before_card);
    assert_eq!(verdict(), before_verdict);
    peer.disconnect();
}

#[test]
fn records_by_an_open_work_pull_would_break_carry_after_a_clean_base_merge() {
    const WORK: &str = "https://github.com/demo/app/pull/43";
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let markdown = machine.root.join(format!("tickets/{ticket}.md"));
    let text = fs::read_to_string(&markdown)
        .unwrap()
        .replace("## Visual change\nNo", "## Visual change\nYes");
    put(&markdown, &text);
    let path = format!("builds/{ticket}/report.md");
    let report = &machine.root.join(&path);
    put(report, "first\na\nb\nc\nlast\n");
    git(&machine.root, &["add", &path]);
    git(
        &machine.root,
        &["commit", "-m", "Base records", "--", &path],
    );
    let base = git(&machine.root, &["rev-parse", "HEAD"]);
    let branch = format!("feat/{ticket}-work");
    git(&machine.root, &["switch", "-c", &branch]);
    put(report, "code-side\na\nb\nc\nlast\n");
    put(&machine.root.join("src/app.rs"), "fn main() {}\n");
    git(&machine.root, &["add", "src/app.rs"]);
    git(
        &machine.root,
        &["commit", "-am", "Work on the code and report"],
    );
    let work_head = git(&machine.root, &["rev-parse", "HEAD"]);
    git(&machine.root, &["switch", "-c", "chore/records", &base]);
    put(report, "first\na\nb\nc\nrecords-side\n");
    git(&machine.root, &["commit", "-am", "Refresh report"]);
    let record_head = git(&machine.root, &["rev-parse", "HEAD"]);
    let mut work = ForgePull::open(WORK, &work_head, &branch, &base);
    work.body = Some("");
    work.changed_files = Some(2);
    write_file_page(
        &machine.home.join("work-files.json"),
        [path.as_str(), "src/app.rs"],
    );
    list_open_work(&machine, &work);
    machine.approve_pull(WORK, &work_head);
    let verdict: PullVerdict = machine.read(&["pull", "show", WORK, "--json"]);
    assert_eq!(verdict.reason, "owner_approved");
    let mut records = records_pull(&record_head, "chore/records", &base, "SUCCESS");
    records.changed_files = Some(1);
    records.save(&machine.home.join("pull.json"));
    forge_files(&machine, [path.as_str()]);
    ask_records(
        &mut peer,
        &run,
        "m1",
        &record_head,
        AnswerOutcome::Unanswered,
    );

    // If the refused records merge were allowed, Git could merge that base cleanly but
    // the overlapping path in this visual PR would no longer qualify for approval carry.
    git(
        &machine.root,
        &["update-ref", "refs/remotes/origin/main", &record_head],
    );
    git(&machine.root, &["switch", &branch]);
    git(
        &machine.root,
        &["merge", "--no-ff", "-m", "Merge moved base", &record_head],
    );
    assert_eq!(
        fs::read_to_string(report).unwrap(),
        "code-side\na\nb\nc\nrecords-side\n"
    );
    let merged_head = git(&machine.root, &["rev-parse", "HEAD"]);
    work.head_ref_oid = &merged_head;
    work.base_ref_oid = &record_head;
    work.save(&machine.home.join("work-pull.json"));
    put(
        &machine.home.join("live-base.json"),
        &format!(
            r#"{{"ref":"refs/heads/main","object":{{"type":"commit","sha":"{record_head}"}}}}"#
        ),
    );
    let verdict: PullVerdict = machine.read(&["pull", "show", WORK, "--json"]);
    assert_eq!(verdict.reason, "stale");
    assert!(!verdict.approved);
    put(
        &markdown,
        &text.replace("## Visual change\nYes", "## Visual change\nNo"),
    );
    let nonvisual: PullVerdict = machine.read(&["pull", "show", WORK, "--json"]);
    assert_eq!(nonvisual.reason, "approval_carried");
    peer.disconnect();
}

#[test]
fn records_asks_read_every_file_page_before_approving() {
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let mut pull = records_pull(
        OLD_HEAD,
        "chore/demo-unrelated-records",
        &machine.base,
        "SUCCESS",
    );
    pull.changed_files = Some(101);
    pull.save(&machine.home.join("pull.json"));
    let first: Vec<_> = (0..100)
        .map(|i| format!("builds/demo-other/record-{i}.md"))
        .collect();
    write_file_page(
        &machine.home.join("files.json"),
        first.iter().map(String::as_str),
    );
    let second = machine.home.join("files-2.json");
    write_file_page(&second, ["src/app.rs"]);
    ask_records(&mut peer, &run, "m1", OLD_HEAD, AnswerOutcome::Unanswered);
    write_file_page(&second, ["tickets/demo-other.md"]);
    ask_records(&mut peer, &run, "m2", OLD_HEAD, AnswerOutcome::Approved);
    peer.disconnect();
}

#[test]
fn an_ordinary_ask_cannot_close_work_with_its_records_merge() {
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let before = card(&machine, &ticket);
    assert_eq!(before.column(), Column::InProgress);
    let branch = format!("chore/{ticket}-records");
    let pull_path = machine.home.join("pull.json");
    let mut pull = records_pull(OLD_HEAD, &branch, &machine.base, "SUCCESS");
    forge_files(
        &machine,
        [
            &format!("tickets/{ticket}.md"),
            "builds/demo-other/report.md",
        ],
    );
    pull.save(&pull_path);
    peer.send(&merge(&run, "m1", OLD_HEAD));
    peer.refused(RefusalCode::NotAllowed);
    pull.state = "MERGED";
    pull.save(&pull_path);
    let mut finish = finish(&run, "f1", FinishOutcome::Merged, Some(OLD_HEAD));
    if let FromForeman::Finish { after_merge, .. } = &mut finish {
        after_merge.push("task install".into());
    }
    peer.send(&finish);
    peer.refused(RefusalCode::NotAllowed);
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert_ne!(shown.status, "closed");
    assert_eq!(card(&machine, &ticket), before);
    peer.disconnect();
}

#[test]
fn a_records_ask_will_not_authorize_code_failed_checks_or_a_racing_base() {
    let machine = Machine::new();
    allow_records_merges(&machine);
    let ticket = machine.ticket("Change code");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    let branch = format!("chore/{ticket}-records");
    let pull_path = machine.home.join("pull.json");
    // Even an owner-approved work pull is not approved by a records ask.
    machine.approve(NEW_HEAD);
    records_pull(NEW_HEAD, &branch, &machine.base, "SUCCESS").save(&pull_path);
    forge_files(&machine, ["tickets/demo-other.md", "src/app.rs"]);
    let before_card = card(&machine, &ticket);
    ask_records(&mut peer, &run, "m1", NEW_HEAD, AnswerOutcome::Unanswered);
    forge_files(
        &machine,
        ["tickets/demo-other.md", "builds/demo-other/report.md"],
    );
    records_pull(OLD_HEAD, &branch, &machine.base, "FAILURE").save(&pull_path);
    ask_records(&mut peer, &run, "m2", OLD_HEAD, AnswerOutcome::Unanswered);
    records_pull(OLD_HEAD, &branch, &machine.base, "SUCCESS").save(&pull_path);
    records_pull(OLD_HEAD, &branch, NEW_HEAD, "SUCCESS")
        .save(&machine.home.join("after-files.json"));
    ask_records(&mut peer, &run, "m3", OLD_HEAD, AnswerOutcome::OutOfDate);
    assert_eq!(card(&machine, &ticket), before_card);
    peer.disconnect();
}

#[test]
fn a_required_install_can_finish_at_the_approved_merged_head() {
    let machine = Machine::new();
    put(
        &machine.root.join(".agents/closeout.toml"),
        "target = 'local'\ninstall = 'task install'\n",
    );
    git(&machine.root, &["add", ".agents/closeout.toml"]);
    git(&machine.root, &["commit", "-m", "Declare install"]);
    let ticket = machine.ticket("Install a change");
    let (mut peer, run) = start_work_pull(&machine, &ticket);
    machine.pull(&ticket, NEW_HEAD, "OPEN");
    machine.approve(NEW_HEAD);
    peer.apply(&merge(&run, "m1", NEW_HEAD), "m1");
    let FromDocket::Answer {
        id,
        outcome: AnswerOutcome::Approved,
        ..
    } = peer.next()
    else {
        panic!("expected approval at the work head");
    };
    peer.ack(&id);
    let report = |id: &str, command: &str| FromForeman::Finish {
        id: id.into(),
        run: run.clone(),
        outcome: FinishOutcome::Merged,
        summary: "Installed".into(),
        commit: Some(NEW_HEAD.into()),
        after_merge: vec![command.into()],
    };
    peer.send(&report("early", "task install"));
    peer.refused(RefusalCode::OutOfDate);
    machine.pull(&ticket, NEW_HEAD, "MERGED");
    machine.exec(&["pull", "show", PULL]);
    let before = card(&machine, &ticket);
    assert_eq!(before.column(), Column::Review);
    assert_eq!(before.pull(), Some(PULL));
    peer.send(&report("blank", " "));
    peer.refused(RefusalCode::Invalid);
    let mut absent = serde_json::to_value(finish(
        &run,
        "absent",
        FinishOutcome::Merged,
        Some(NEW_HEAD),
    ))
    .unwrap();
    absent.as_object_mut().unwrap().remove("after_merge");
    let mut empty = absent.clone();
    empty["id"] = "empty".into();
    empty["after_merge"] = serde_json::json!([]);
    for frame in [
        absent,
        empty,
        serde_json::to_value(report("wrong", "true")).unwrap(),
    ] {
        peer.send_raw(&frame.to_string());
        let reply = peer.next();
        let FromDocket::Refusal {
            code: RefusalCode::NotAllowed,
            message,
            ..
        } = reply
        else {
            panic!("a missing install must refuse finish: {reply:?}");
        };
        assert_eq!(message.lines().last(), Some(r#"missing: "task install""#));
        let shown: Shown = machine.read(&["show", &ticket, "--json"]);
        assert_ne!(shown.status, "closed");
        assert_eq!(card(&machine, &ticket), before);
    }
    machine.exec(&["column", "wait", &ticket, "--reason", "Verify install"]);
    let blocked = card(&machine, &ticket);
    assert_eq!(blocked.column(), Column::Blocked);
    machine.exec(&["pull", "show", PULL]);
    assert_eq!(card(&machine, &ticket), blocked);
    machine.exec(&["column", "clear", &ticket]);
    assert_eq!(card(&machine, &ticket).column(), Column::Review);
    peer.apply(&report("f1", "  task install\t"), "f1");
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert_eq!(shown.status, "closed");
    assert_eq!(card(&machine, &ticket).column(), Column::Done);
    let capacity: Capacity = machine.read(&["capacity", "--json"]);
    assert_eq!(capacity.running, 0);
    peer.disconnect();
}

fn merge_and_finish() {
    let machine = Machine::new();
    let ticket = machine.ticket("Change code");
    schedule_card(&machine, &ticket);
    let mut peer = machine.session();
    assert_eq!(peer.hello(&[]), []);
    let offered = peer.next();
    let (id, run, _, _) = start(&offered);
    peer.ack(id);
    peer.apply(&progress(run), "p1");
    machine.forge();
    machine.pull(&ticket, NEW_HEAD, "OPEN");
    machine.approve(OLD_HEAD);
    peer.apply(&merge(run, "m1", OLD_HEAD), "m1");
    let answer = peer.next();
    let FromDocket::Answer {
        id,
        outcome,
        commit,
        ..
    } = answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (outcome, commit.as_deref()),
        (AnswerOutcome::OutOfDate, Some(OLD_HEAD))
    );
    assert_eq!(card(&machine, &ticket).column(), Column::InProgress);
    peer.ack(&id);
    peer.apply(&merge(run, "m2", NEW_HEAD), "m2");
    let waiting = card(&machine, &ticket);
    assert_eq!(waiting.column(), Column::Blocked);
    assert_eq!(waiting.pull(), Some(PULL));
    peer.apply(&merge(run, "m2", NEW_HEAD), "m2");
    assert_eq!(card(&machine, &ticket), waiting);
    peer.send(&finish(run, "f1", FinishOutcome::Merged, Some(NEW_HEAD)));
    peer.refused(RefusalCode::NotAllowed);
    machine.approve(NEW_HEAD);
    let answer = peer.next();
    let FromDocket::Answer {
        id,
        outcome,
        commit,
        ..
    } = answer
    else {
        panic!("{answer:?}")
    };
    assert_eq!(
        (outcome, commit.as_deref()),
        (AnswerOutcome::Approved, Some(NEW_HEAD))
    );
    peer.ack(&id);
    assert_eq!(card(&machine, &ticket).column(), Column::Ready);
    machine.pull(&ticket, NEW_HEAD, "MERGED");
    let finished = finish(run, "f2", FinishOutcome::Merged, Some(NEW_HEAD));
    peer.apply(&finished, "f2");
    let shown: Shown = machine.read(&["show", &ticket, "--json"]);
    assert_eq!(shown.status, "closed");
    assert_eq!(card(&machine, &ticket).column(), Column::Done);
    peer.disconnect();
}
