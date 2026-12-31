//! Phone Approve against a fake forge whose pull request head can advance from A to B.
use super::Outcome;
use crate::inbox::{
    CHANGED, MOVED, State, View,
    data::{Details, Item, Record, Snapshot, read_with},
    write::{self, Boundary, Done, Intent, Job},
};
use docket_core::pull::receipt::{Store, Verdict};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const URL: &str = "https://github.com/example/atlas/pull/42";

#[derive(Clone)]
struct Switch(Arc<AtomicBool>);
impl Switch {
    fn new(on: bool) -> Self {
        Self(Arc::new(AtomicBool::new(on)))
    }

    fn set(&self, on: bool) {
        self.0.store(on, Ordering::SeqCst);
    }
}
impl Boundary for Switch {
    fn proved(&self, _: &Path) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) -> std::io::Result<()> {
    use std::io::Write as _;
    fs::File::create(path)?.write_all(text.as_ref())
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env_clear()
        .env("HOME", root)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
}

struct Fixture {
    dir: tempfile::TempDir,
    root: PathBuf,
    path: OsString,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("atlas")).unwrap();
        let root = dir.path().join("atlas").canonicalize().unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        fs::create_dir(root.join("tickets")).unwrap();
        put(root.join("docket.toml"), "prefix = 'atlas'\n").unwrap();
        git(&root, &["add", "."]);
        git(
            &root,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.test",
                "commit",
                "-qm",
                "Fixture",
            ],
        );
        git(
            &root,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/atlas",
            ],
        );
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(
            &root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        let bin = dir.path().join("bin");
        fs::create_dir(&bin).unwrap();
        // Written by a clean child so a parallel fork cannot hold the script open.
        let script = "#!/bin/sh\nd=$(dirname \"$0\")\ncase \"$1 $2\" in\n'pr list') /bin/cat \"$d/pulls.json\";;\n'pr view') /bin/cat \"$d/view.json\";;\n*) exit 91;;\nesac\n";
        let status = Command::new("/bin/sh")
            .env_clear()
            .args([
                "-c",
                r#"printf '%s' "$1" > "$2" && chmod 700 "$2""#,
                "fixture",
                script,
            ])
            .arg(bin.join("gh"))
            .status()
            .unwrap();
        assert!(status.success());
        let path = std::env::join_paths([&bin, Path::new("/usr/bin"), Path::new("/bin")]).unwrap();
        let fixture = Self { dir, root, path };
        fixture.advance(A);
        fixture
    }

    /// Point the fake forge at `head`, as a push to the pull request would.
    fn advance(&self, head: &str) {
        let row = format!(
            r#"{{"number":42,"title":"Add the export","url":"{URL}","headRefName":"feat/atlas-42-export","headRefOid":"{head}","baseRefName":"main","createdAt":"2026-12-20T00:00:00Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[],"body":"Review: [Checklist](https://example.test/checklist)","files":[]}}"#
        );
        let bin = self.dir.path().join("bin");
        put(bin.join("pulls.json"), format!("[{row}]")).unwrap();
        put(
            bin.join("view.json"),
            format!(
                r#"{{"url":"{URL}","state":"OPEN","headRefOid":"{head}","headRefName":"feat/atlas-42-export","baseRefName":"main"}}"#
            ),
        )
        .unwrap();
    }

    fn listing(&self, text: &str) {
        put(self.dir.path().join("bin/pulls.json"), text).unwrap();
    }

    fn details(&self) -> Details {
        let (mut rows, incomplete) = read_with(
            &self.root,
            std::slice::from_ref(&self.root),
            Some(&self.path),
        )
        .unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 1);
        rows.remove(0)
    }

    fn store(&self) -> Store<'static> {
        Store::local(URL, &self.root, false).unwrap()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot::of_pulls(&self.root, "atlas", vec![self.details()])
    }

    /// A view opened on the pull request at its detail screen.
    fn opened(&self, switch: &Switch) -> View {
        let mut view = View::with_boundary(Box::new(switch.clone()));
        view.settle(self.snapshot());
        view.apply(crate::inbox::Event::Open);
        assert_eq!(view.state, State::Detail);
        view
    }

    fn save(&self, details: &Details, on: bool) -> Outcome {
        super::save(&self.root, details, &Switch::new(on), Some(&self.path))
    }

    /// With `DOCKET_PHONE_APPROVE_KEEP=<file>` set, leave the fixture and a config for
    /// `docket pull show`, and write its directory and search path to `<file>`.
    fn keep_for_show(self) {
        let Some(note) = std::env::var_os("DOCKET_PHONE_APPROVE_KEEP") else {
            return;
        };
        let cfg = self.dir.path().join("config/docket");
        fs::create_dir_all(&cfg).unwrap();
        put(
            cfg.join("config.toml"),
            format!("repos = [{:?}]\n", self.root.display().to_string()),
        )
        .unwrap();
        let path = self.path.clone();
        let dir = self.dir.keep();
        put(note, format!("{}\n{}\n", dir.display(), path.display())).unwrap();
    }
}

#[test]
fn approving_a_saves_that_exact_head_and_nothing_else() {
    let fx = Fixture::new();
    let details = fx.details();
    assert_eq!(details.head, A);
    let outcome = fx.save(&details, true);
    assert!(matches!(outcome, Outcome::Saved { .. }), "{outcome:?}");
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
    assert_eq!(fx.store().check(B), Verdict::Stale);
    fx.keep_for_show();
}

#[test]
fn a_marked_pull_with_design_gaps_can_be_approved() {
    let fx = Fixture::new();
    put(
        fx.root.join("tickets/atlas-42.md"),
        "---\nid: atlas-42\ntitle: Add the export\nstatus: open\ntype: task\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: [design]\ncreated: 2026-12-20\nclosed: null\nclose_reason: null\n---\n",
    )
    .unwrap();
    let details = fx.details();
    assert!(matches!(details.review.gaps.as_slice(), [_, ..]));
    let outcome = fx.save(&details, true);
    assert!(matches!(outcome, Outcome::Saved { .. }), "{outcome:?}");
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
    assert_eq!(fx.store().check(B), Verdict::Stale);
}

#[test]
fn a_head_that_moved_before_confirmation_writes_no_receipt_for_a_or_b() {
    let fx = Fixture::new();
    let details = fx.details();
    fx.advance(B);
    assert_eq!(fx.save(&details, true), Outcome::Moved);
    assert_eq!(fx.store().check(A), Verdict::Missing);
    assert_eq!(fx.store().check(B), Verdict::Missing);
    // Redraw shows B, never a silent switch.
    assert_eq!(fx.details().head, B);
}

#[test]
fn a_pull_that_closed_or_cannot_be_read_writes_nothing() {
    let fx = Fixture::new();
    let details = fx.details();
    fx.listing("[]");
    assert_eq!(fx.save(&details, true), Outcome::Moved);
    fx.listing("not a listing");
    let unreadable = fx.save(&details, true);
    // A failed read is not evidence that the head moved.
    assert!(matches!(unreadable, Outcome::Refused(_)), "{unreadable:?}");
    assert_eq!(fx.store().check(A), Verdict::Missing);
}

#[test]
fn an_unproved_owner_boundary_never_reaches_the_writer() {
    let fx = Fixture::new();
    let outcome = fx.save(&fx.details(), false);
    assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
    assert_eq!(fx.store().check(A), Verdict::Missing);
}

#[test]
fn an_approval_already_on_record_is_not_written_twice() {
    let fx = Fixture::new();
    let details = fx.details();
    assert!(matches!(fx.save(&details, true), Outcome::Saved { .. }));
    let again = fx.save(&details, true);
    assert!(matches!(again, Outcome::Refused(_)), "{again:?}");
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
}

/// Run the job the way the loop does, against the fake forge.
fn run(fx: &Fixture, view: &mut View, on: bool) -> Done {
    assert_eq!(view.state, State::Saving);
    let job: Job = view.job.take().expect("one send needs a job");
    let done = write::execute_with(&job, &Switch::new(on), Some(&fx.path));
    view.finish(&done);
    done
}

#[test]
fn review_needs_a_then_a_capital_a_and_nothing_else_sends() {
    let fx = Fixture::new();
    let switch = Switch::new(true);
    let mut view = fx.opened(&switch);
    // Opening, Enter, or the confirm key in Detail sends nothing.
    view.apply(crate::inbox::Event::Open);
    view.press('A');
    view.press('s');
    assert_eq!(view.state, State::Detail);
    assert!(view.job.is_none());
    view.press('a');
    assert_eq!(view.state, State::Review);
    assert_eq!(view.intent, Some(Intent::Approve));
    // Enter, `s` and lowercase `a` never confirm an approval.
    view.apply(crate::inbox::Event::Open);
    view.press('s');
    view.press('a');
    assert_eq!(view.state, State::Review);
    assert!(view.job.is_none());
    // A refresh that changes nothing leaves the confirmation in place.
    view.settle(fx.snapshot());
    assert_eq!(view.state, State::Review);
    view.press('A');
    assert_eq!(view.state, State::Saving);
    // Extra input during the save submits nothing more.
    view.press('A');
    view.press('a');
    view.apply(crate::inbox::Event::Refresh);
    assert_eq!(view.state, State::Saving);
    let done = run(&fx, &mut view, true);
    assert!(matches!(done, Done::Saved(_)), "{done:?}");
    assert_eq!(view.state, State::Queue);
    assert!(
        view.banner
            .as_deref()
            .is_some_and(|b| b.starts_with("Approved for this head"))
    );
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
}

#[test]
fn a_head_that_moves_before_the_confirmation_is_refused_with_the_exact_text() {
    let fx = Fixture::new();
    let mut view = fx.opened(&Switch::new(true));
    view.press('a');
    fx.advance(B);
    view.press('A');
    let done = run(&fx, &mut view, true);
    assert_eq!(done, Done::Moved);
    assert_eq!(view.banner.as_deref(), Some(MOVED));
    assert_eq!(
        MOVED,
        "Pull request changed. Nothing approved. Review the new head."
    );
    assert_eq!(fx.store().check(A), Verdict::Missing);
    assert_eq!(fx.store().check(B), Verdict::Missing);
}

#[test]
fn back_from_review_cancels_without_a_write() {
    let fx = Fixture::new();
    let mut view = fx.opened(&Switch::new(true));
    view.press('a');
    view.apply(crate::inbox::Event::Back);
    assert_eq!(view.state, State::Detail);
    assert!(view.intent.is_none());
    view.press('A');
    assert!(view.job.is_none());
}

#[test]
fn losing_the_owner_boundary_refuses_at_prepare_and_at_confirm() {
    let fx = Fixture::new();
    let switch = Switch::new(true);
    let mut view = fx.opened(&switch);
    switch.set(false);
    view.press('a');
    assert_eq!(view.state, State::Detail);
    assert_eq!(view.banner.as_deref(), Some("Owner access required"));
    switch.set(true);
    view.press('a');
    assert_eq!(view.state, State::Review);
    switch.set(false);
    view.press('A');
    assert_eq!(view.state, State::Queue);
    assert!(view.job.is_none());
    assert_eq!(fx.store().check(A), Verdict::Missing);
}

#[test]
fn without_the_boundary_a_pull_never_offers_review() {
    let fx = Fixture::new();
    let mut view = fx.opened(&Switch::new(false));
    view.press('a');
    assert_eq!(view.state, State::Detail);
    view.press('A');
    assert!(view.job.is_none());
}

#[test]
fn a_head_change_seen_during_review_drops_the_review_and_shows_the_new_head() {
    let fx = Fixture::new();
    let mut view = fx.opened(&Switch::new(true));
    view.press('a');
    fx.advance(B);
    assert!(view.settle(fx.snapshot()));
    assert_eq!(view.state, State::Queue);
    assert!(view.intent.is_none());
    assert_eq!(view.banner.as_deref(), Some(MOVED));
    // The same row, now at B, stays selected for the next review.
    let Some(Record::Pull(details)) = view.selected_item().map(|i: &Item| &i.record) else {
        panic!("selected pull");
    };
    assert_eq!(details.head, B);
    view.press('A');
    assert!(view.job.is_none());
}

#[test]
fn a_changed_input_other_than_the_head_does_not_claim_the_head_moved() {
    let fx = Fixture::new();
    let mut view = fx.opened(&Switch::new(true));
    view.press('a');
    let listing = fs::read_to_string(fx.dir.path().join("bin/pulls.json")).unwrap();
    fx.listing(&listing.replace("MERGEABLE", "UNKNOWN"));
    assert_eq!(fx.details().head, A);
    view.settle(fx.snapshot());
    assert_eq!(view.state, State::Queue);
    assert_eq!(view.banner.as_deref(), Some(CHANGED));
}
