//! docket-nu9: an unlinked project whose work branch is not its default branch
//! approves only recorded pull requests into the work branch.
use super::{ALPHA_PULL, HEAD, Session, Shell, assert_approved};
use crate::pulls::tests::{SAMPLE, stub};
use std::{fs, io::Write as _, path::Path, process::Command};

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .trim()
        .to_owned()
}

/// Register `branch` in a scratch clone, as `docket work-branch BRANCH --owner` does.
fn register(root: &Path, branch: &str) {
    let store = root.join(".git").join("docket");
    fs::create_dir_all(&store).expect("store");
    fs::File::create(store.join("work-branch"))
        .and_then(|mut file| file.write_all(format!("{branch}\n").as_bytes()))
        .expect("register");
}

/// Alpha with `develop` cached on origin and registered as its work branch.
fn session(listing: &str) -> (Session, docket_core::question::Questions) {
    let mut s = Session::sized(1158., 689.);
    let (store, _) = s.ask(None);
    let root = s.dir.path().join("alpha");
    // Recorded pull requests are read from HEAD, so the clone needs one commit.
    git(
        &root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "--allow-empty",
            "-qm",
            "seed",
        ],
    );
    let main = git(&root, &["rev-parse", "refs/remotes/origin/main"]);
    git(&root, &["update-ref", "refs/remotes/origin/develop", &main]);
    register(&root, "develop");
    stub(s.dir.path(), &format!("echo '{listing}'"));
    s.shell.update(&mut s.app, |shell, _| {
        shell.pulls.path = Some(s.dir.path().into());
    });
    s.hit("Pull requests");
    s.draw();
    (s, store)
}

fn shot(s: &mut Session, name: &str) {
    if let Some(dir) = std::env::var_os("WORK_BRANCH_SHOTS") {
        s.save_offscreen_fixture(dir, name);
    }
}

fn into_develop() -> String {
    SAMPLE.replace(r#""baseRefName":"main""#, r#""baseRefName":"develop""#)
}

#[test]
fn pull_into_the_default_branch_is_another_target() {
    let (mut s, store) = session(SAMPLE);
    assert!(s.visible("Other target branches (1)"));
    assert!(!s.visible("Approve"));
    s.hit("Pull alpha #7");
    s.draw();
    assert!(s.visible("You merge and deploy this one yourself."));
    assert!(!s.visible("Approve"));
    shot(&mut s, "other-target");

    // Retargeted to the work branch, it becomes approvable.
    stub(s.dir.path(), &format!("echo '{}'", into_develop()));
    s.wait(10_000);
    s.shell.update(&mut s.app, Shell::activate_pulls);
    s.app.run_until_parked();
    s.draw();
    assert!(!s.visible("Other target branches (1)"));
    s.hit("Approve");
    assert_approved(&store, ALPHA_PULL, HEAD);
}

#[test]
fn unrecorded_pull_is_managed_on_github() {
    let listing = into_develop().replace("feat/test-1.1-index", "deps/image-decoder-3.2");
    let (mut s, _store) = session(&listing);
    assert!(s.visible("Managed on GitHub (1)"));
    assert!(!s.visible("Approve"));

    // Recording never commits onto a branch other than the work branch.
    let root = s.dir.path().join("alpha");
    let before = git(&root, &["rev-parse", "HEAD"]);
    let branch = git(&root, &["symbolic-ref", "--short", "HEAD"]);
    s.hit("Pull alpha #7");
    s.draw();
    s.hit("Record in Docket");
    s.app.run_until_parked();
    s.draw();
    let refused = format!("On {branch:?}, not work branch \"develop\".");
    shot(&mut s, "record-refused");
    assert!(
        s.visible(&format!("Not recorded. alpha: {refused}")),
        "{refused}"
    );
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), before);
    assert!(!root.join("recorded-pulls.txt").exists());

    // On the work branch the record lands and the pull becomes approvable.
    git(&root, &["checkout", "-q", "-b", "develop"]);
    s.hit("Record in Docket");
    s.app.run_until_parked();
    s.draw();
    assert!(!s.visible("Managed on GitHub (1)"));
    assert!(s.visible("Approve"));
    assert_eq!(git(&root, &["rev-parse", &branch]), before);
}

#[test]
fn unresolved_work_branch_fails_approval_with_the_resolution_error() {
    let (mut s, _store) = session(&into_develop());
    let root = s.dir.path().join("alpha");
    // Without a cached origin/HEAD nothing resolves; the card keeps its Approve button.
    git(
        &root,
        &["symbolic-ref", "--delete", "refs/remotes/origin/HEAD"],
    );
    s.hit("Approve");
    s.draw();
    let failure = s
        .shell
        .update(&mut s.app, |shell, _| shell.pulls.failure(ALPHA_PULL))
        .expect("failure");
    assert_eq!(failure, "Work branch unknown: run docket branch.");
    shot(&mut s, "approve-unresolved");
    assert!(s.visible(&failure), "{failure}");
    let receipts = docket_core::pull::receipt::Store::local(ALPHA_PULL, &root, false).unwrap();
    assert_eq!(
        receipts.check(HEAD),
        docket_core::pull::receipt::Verdict::Missing
    );
}
