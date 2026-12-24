//! Phone Approve against a fake forge whose pull request head can advance from A to B.
use super::{Outcome, Owner, Pin};
use crate::inbox::{
    CHANGED, Event, MOVED, State, View, approve,
    data::{Details, Snapshot, read_with},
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

struct Switch(AtomicBool);
impl Switch {
    fn new(on: bool) -> Arc<Self> {
        Arc::new(Self(AtomicBool::new(on)))
    }
}
impl Owner for Switch {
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

    fn pin(&self) -> Pin {
        Pin {
            root: self.root.clone(),
            details: self.details(),
        }
    }

    fn store(&self) -> Store<'static> {
        Store::local(URL, &self.root, false).unwrap()
    }

    fn view(&self, owner: &Arc<Switch>) -> View {
        let owner: Arc<dyn Owner> = Arc::<Switch>::clone(owner);
        let mut view = View::new(owner);
        view.settle(Snapshot::of_pulls(
            &self.root,
            "atlas",
            vec![self.details()],
        ));
        view
    }
}

#[test]
fn approving_a_saves_that_exact_head_and_nothing_else() {
    let fx = Fixture::new();
    let pin = fx.pin();
    assert_eq!(pin.details.head, A);
    let owner = Switch::new(true);
    let outcome = approve::save(&pin, owner.as_ref(), Some(&fx.path));
    assert!(outcome.saved(), "{outcome:?}");
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
    assert_eq!(fx.store().check(B), Verdict::Stale);
    fx.keep_for_show();
}

#[test]
fn a_head_that_moved_before_confirmation_writes_no_receipt_for_a_or_b() {
    let fx = Fixture::new();
    let pin = fx.pin();
    fx.advance(B);
    let outcome = approve::save(&pin, Switch::new(true).as_ref(), Some(&fx.path));
    assert_eq!(outcome, Outcome::Moved);
    assert_eq!(
        outcome.text(),
        "Pull request changed. Nothing approved. Review the new head."
    );
    assert_eq!(fx.store().check(A), Verdict::Missing);
    assert_eq!(fx.store().check(B), Verdict::Missing);
    // Redraw shows B, never a silent switch.
    assert_eq!(fx.details().head, B);
}

#[test]
fn a_pull_that_closed_or_cannot_be_read_writes_nothing() {
    let fx = Fixture::new();
    let pin = fx.pin();
    let owner = Switch::new(true);
    fx.listing("[]");
    assert_eq!(
        approve::save(&pin, owner.as_ref(), Some(&fx.path)),
        Outcome::Moved
    );
    fx.listing("not a listing");
    let unreadable = approve::save(&pin, owner.as_ref(), Some(&fx.path));
    // A failed read is not evidence that the head moved.
    assert!(matches!(unreadable, Outcome::Refused(_)), "{unreadable:?}");
    assert!(!unreadable.text().contains("changed"));
    assert_eq!(fx.store().check(A), Verdict::Missing);
}

#[test]
fn an_unproved_owner_boundary_never_reaches_the_writer() {
    let fx = Fixture::new();
    let outcome = approve::save(&fx.pin(), Switch::new(false).as_ref(), Some(&fx.path));
    assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
    assert_eq!(fx.store().check(A), Verdict::Missing);
}

#[test]
fn an_approval_already_on_record_is_not_written_twice() {
    let fx = Fixture::new();
    let pin = fx.pin();
    let owner = Switch::new(true);
    assert!(approve::save(&pin, owner.as_ref(), Some(&fx.path)).saved());
    let again = approve::save(&pin, owner.as_ref(), Some(&fx.path));
    assert!(matches!(again, Outcome::Refused(_)), "{again:?}");
    assert_eq!(fx.store().check(A), Verdict::OwnerApproved);
}

impl Fixture {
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

fn open_pull(view: &mut View) {
    assert_eq!(view.state, State::Queue);
    view.apply(Event::Open);
    assert_eq!(view.state, State::Detail);
}

#[test]
fn review_needs_prepare_then_a_separate_confirm_and_enter_is_never_it() {
    let fx = Fixture::new();
    let mut view = fx.view(&Switch::new(true));
    open_pull(&mut view);
    assert!(view.can_approve);
    // Opening, or Enter in Detail, sends nothing and starts no review.
    view.apply(Event::Open);
    assert_eq!(view.state, State::Detail);
    assert!(view.take_save().is_none());
    view.apply(Event::Prepare);
    assert_eq!(view.state, State::Review);
    // Enter is Open; in Review it does nothing, and nothing is saved.
    view.apply(Event::Open);
    assert_eq!(view.state, State::Review);
    assert!(view.take_save().is_none());
    // A refresh that changes nothing leaves the review and its confirmation in place.
    view.settle(Snapshot::of_pulls(&fx.root, "atlas", vec![fx.details()]));
    assert_eq!(view.state, State::Review);
    view.apply(Event::Confirm);
    assert_eq!(view.state, State::Saving);
    let pin = view.take_save().expect("one save");
    assert_eq!(pin.details.head, A);
    // Extra confirmation and refresh input during the save submit nothing.
    view.apply(Event::Confirm);
    view.apply(Event::Prepare);
    view.apply(Event::Refresh);
    assert!(view.take_save().is_none());
    assert_eq!(view.state, State::Saving);
    let (_, read) = view.finish(&Outcome::Saved {
        notice_failure: None,
    });
    assert!(read);
    assert_eq!(view.state, State::Queue);
    assert_eq!(view.notice.as_ref().unwrap().0, "Approved for this head");
}

#[test]
fn back_from_review_cancels_without_a_write() {
    let fx = Fixture::new();
    let mut view = fx.view(&Switch::new(true));
    open_pull(&mut view);
    view.apply(Event::Prepare);
    view.apply(Event::Back);
    assert_eq!(view.state, State::Detail);
    assert!(view.pin.is_none());
    view.apply(Event::Confirm);
    assert!(view.take_save().is_none());
}

#[test]
fn losing_the_owner_boundary_refuses_at_prepare_and_at_confirm() {
    let fx = Fixture::new();
    let owner = Switch::new(true);
    let mut view = fx.view(&owner);
    open_pull(&mut view);
    owner.0.store(false, Ordering::SeqCst);
    view.apply(Event::Prepare);
    assert_eq!(view.state, State::Detail);
    assert!(
        view.notice
            .as_ref()
            .unwrap()
            .0
            .starts_with("Owner access required")
    );
    owner.0.store(true, Ordering::SeqCst);
    view.apply(Event::Prepare);
    assert_eq!(view.state, State::Review);
    owner.0.store(false, Ordering::SeqCst);
    let (_, read) = view.apply(Event::Confirm);
    assert!(read);
    assert_eq!(view.state, State::Queue);
    assert!(view.take_save().is_none());
    assert!(!view.can_approve);
}

#[test]
fn without_the_boundary_a_pull_never_offers_review() {
    let fx = Fixture::new();
    let mut view = fx.view(&Switch::new(false));
    open_pull(&mut view);
    assert!(!view.can_approve);
    view.apply(Event::Prepare);
    assert_eq!(view.state, State::Detail);
    view.apply(Event::Confirm);
    assert!(view.take_save().is_none());
}

#[test]
fn a_head_change_seen_during_review_drops_the_review_and_shows_the_new_head() {
    let fx = Fixture::new();
    let mut view = fx.view(&Switch::new(true));
    open_pull(&mut view);
    view.apply(Event::Prepare);
    fx.advance(B);
    assert!(view.settle(Snapshot::of_pulls(&fx.root, "atlas", vec![fx.details()])));
    assert_eq!(view.state, State::Queue);
    assert!(view.pin.is_none());
    assert_eq!(view.notice.as_ref().unwrap().0, MOVED);
    // The same row, now at B, stays selected for the next review.
    let Some(crate::inbox::Record::Pull(details)) = view.selected_item().map(|i| &i.record) else {
        panic!("selected pull");
    };
    assert_eq!(details.head, B);
    view.apply(Event::Confirm);
    assert!(view.take_save().is_none());
}

#[test]
fn a_changed_input_other_than_the_head_does_not_claim_the_head_moved() {
    let fx = Fixture::new();
    let mut view = fx.view(&Switch::new(true));
    open_pull(&mut view);
    view.apply(Event::Prepare);
    let listing = fs::read_to_string(fx.dir.path().join("bin/pulls.json")).unwrap();
    fx.listing(&listing.replace("MERGEABLE", "UNKNOWN"));
    assert_eq!(fx.details().head, A);
    view.settle(Snapshot::of_pulls(&fx.root, "atlas", vec![fx.details()]));
    assert_eq!(view.state, State::Queue);
    assert_eq!(view.notice.as_ref().unwrap().0, CHANGED);
}

#[test]
fn only_a_pull_request_can_enter_review() {
    let mut view = View::new(Switch::new(true));
    view.settle(Snapshot::default());
    view.apply(Event::Prepare);
    assert_eq!(view.state, State::Queue);
}
