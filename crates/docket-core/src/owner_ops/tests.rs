use super::*;
use crate::{
    question::{Draft, Kind},
    steps::State as StepState,
};
use std::{fs, io::Write as _, process::Command};

fn put(path: &Path, value: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(value.as_bytes())
        .unwrap();
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    fs::create_dir(dir.path().join("tickets")).unwrap();
    put(&dir.path().join("docket.toml"), "prefix = 'app'\n");
    put(
        &dir.path().join("tickets/app-1.md"),
        "---\nid: app-1\ntitle: Release\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-20\nclosed: null\nclose_reason: null\n---\n",
    );
    dir
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
}

#[test]
fn a_stale_question_response_does_not_replace_the_saved_answer() {
    let dir = repo();
    let store = Questions::open(dir.path()).unwrap();
    let seen = store
        .create(Draft {
            ticket: Some("app-1".into()),
            pull: None,
            kind: Kind::Text,
            title: "Release name".into(),
            ask: "What name should go in the notes?".into(),
            options: vec![],
            recommendation: None,
            asked_by: None,
            evidence: vec![],
        })
        .unwrap();
    let saved = respond_question(
        dir.path(),
        &seen,
        Action::Write("Orchid".into()),
        QuestionRepeat::Once,
        false,
    )
    .unwrap();
    let on_disk = store.show(&seen.header.id).unwrap();
    assert_eq!(on_disk.header.status, State::Answered);
    assert_eq!(saved.question, on_disk);
    let (_, delivered) = saved.notice.unwrap().deliver(None);
    assert!(delivered.is_err());
    assert_eq!(store.show(&seen.header.id).unwrap(), on_disk);
    assert!(
        respond_question(
            dir.path(),
            &seen,
            Action::Write("Iris".into()),
            QuestionRepeat::Once,
            false
        )
        .is_err()
    );
    assert_eq!(store.show(&seen.header.id).unwrap(), on_disk);
}

#[test]
fn step_outcome_uses_the_displayed_snapshot() {
    let dir = repo();
    let store = Steps::open(dir.path()).unwrap();
    let seen = store
        .create(
            Some("app-1"),
            "Check export",
            "Tell the coordinator",
            None,
            "t1",
        )
        .unwrap();
    let (saved, _) = respond_step(dir.path(), &seen, StepOutcome::Done(Some("12 rows"))).unwrap();
    assert_eq!(saved.state, StepState::Done);
    assert_eq!(saved.result.as_deref(), Some("12 rows"));
    assert!(
        respond_step(
            dir.path(),
            &seen,
            StepOutcome::CannotDo("Export unavailable")
        )
        .is_err()
    );
    assert!(store.list().unwrap().contains(&saved));
}

const PULL_URL: &str = "https://github.com/demo/app/pull/42";
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEXT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn approval_does_not_publish_when_the_displayed_target_is_now_a_release() {
    use crate::pull::receipt::{Store, Verdict};
    let dir = repo();
    let root = dir.path();
    let listing = format!(
        r#"[{{"number":42,"url":"{PULL_URL}","title":"Export","headRefName":"export","headRefOid":"{HEAD}","baseRefName":"release","createdAt":"2026-12-20T00:00:00Z","isDraft":false,"mergeable":"MERGEABLE","body":"","files":[]}}]"#
    );
    let displayed = pull_listing::parse_open_pulls(listing.as_bytes())
        .unwrap()
        .pop()
        .unwrap();
    let review = crate::design_review::Review::default();
    let approval = pull::Approval::reviewed(
        &displayed.metadata,
        &displayed.body,
        &review,
        pull::DisplayedEvidence::Unmarked,
        pull::State::Mergeable,
    )
    .unwrap();

    git(
        root,
        &["remote", "add", "origin", "https://github.com/demo/app"],
    );
    put(
        &root.join("docket.toml"),
        "prefix = 'app'\nrelease_branches = ['release']\n",
    );
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.org",
            "commit",
            "-qm",
            "declare a release target",
        ],
    );
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        root,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );

    let store = Store::local(PULL_URL, root, false).unwrap();
    assert!(store.rules().is_release_target("release"));
    assert!(store.allows_pull("export", "release").is_ok());
    let result = approval.publish(root, false, None, &NoPictures);
    assert!(
        matches!(result, Err(pull::ApprovalError::Save { refresh: true, .. })),
        "{result:?}"
    );
    assert_eq!(store.check(HEAD), Verdict::Missing);
}

struct NoPictures;
impl pull::Pictures for NoPictures {
    fn visible(&self, _: &str, _: crate::evidence::Source) -> Vec<String> {
        Vec::new()
    }

    fn readable(&self, _: &Path, _: &str, _: crate::evidence::Source) -> bool {
        false
    }
}

#[cfg(unix)]
fn install_forge(root: &Path, listing: &str) {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir_in(root).unwrap();
    let staged = dir.path().join("gh");
    let script = format!("#!/bin/sh\nprintf '%s' '{listing}'\n");
    // A parallel fork could inherit a writer opened by the test process.
    let status = Command::new("/bin/sh")
        .env_clear()
        .args(["-c", r#"printf '%s' "$1" > "$2""#, "fixture", &script])
        .arg(&staged)
        .status()
        .unwrap();
    assert!(status.success(), "writing fake gh: {status}");
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o700)).unwrap();
    fs::rename(staged, root.join("gh")).unwrap();
}

#[cfg(unix)]
#[test]
fn marked_repo_rechecks_the_live_head_before_issuing_the_exact_receipt() {
    use crate::pull::receipt::{Store, Verdict};
    let dir = repo();
    let root = dir.path();
    let ticket = root.join("tickets/app-1.md");
    put(
        &ticket,
        &fs::read_to_string(&ticket)
            .unwrap()
            .replace("labels: []", "labels: [design]"),
    );
    git(
        root,
        &["remote", "add", "origin", "https://github.com/demo/app"],
    );
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.org",
            "commit",
            "-qm",
            "seed",
        ],
    );
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(
        root,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );

    let listing = format!(
        r#"[{{"number":42,"url":"{PULL_URL}","title":"Export","headRefName":"export","headRefOid":"{HEAD}","baseRefName":"main","createdAt":"2026-12-20T00:00:00Z","isDraft":false,"mergeable":"MERGEABLE","body":"","files":[]}}]"#
    );
    let displayed = pull_listing::parse_open_pulls(listing.as_bytes())
        .unwrap()
        .pop()
        .unwrap();
    let review = crate::design_review::Review::default();
    let approval = pull::Approval::reviewed(
        &displayed.metadata,
        &displayed.body,
        &review,
        pull::DisplayedEvidence::Unmarked,
        displayed.metadata.readiness().decision(),
    )
    .unwrap();
    let path = std::env::join_paths([root, Path::new("/usr/bin"), Path::new("/bin")]).unwrap();
    let store = Store::local(PULL_URL, root, false).unwrap();
    for changed in [
        listing.replace(HEAD, NEXT),
        listing.replace("MERGEABLE", "CONFLICTING"),
    ] {
        install_forge(root, &changed);
        assert!(matches!(
            approval.publish(root, false, Some(&path), &NoPictures),
            Err(pull::ApprovalError::Save { refresh: true, .. })
        ));
        assert_eq!(store.check(HEAD), Verdict::Missing);
        assert_eq!(store.check(NEXT), Verdict::Missing);
    }
    install_forge(root, &listing);
    let notice = approval
        .publish(root, false, Some(&path), &NoPictures)
        .unwrap();
    assert_eq!(notice.url(), PULL_URL);
    assert_eq!(notice.head(), HEAD);
    assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
    assert_eq!(store.check(NEXT), Verdict::Stale);
}
