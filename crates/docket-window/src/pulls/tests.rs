use super::{
    Duration, Path,
    gh::{fetch, parse},
};
use std::{fs, os::unix::fs::PermissionsExt};

// gh 2.106 pr list, sanitized and reduced to the fields we consume.
pub(crate) const SAMPLE: &str = r#"[{"number":7,"title":"Rebuild index","headRefName":"feat/test-1.1-index","url":"https://github.com/demo/alpha/pull/7","createdAt":"2026-12-13T11:24:38Z","isDraft":false,"mergeable":"MERGEABLE","statusCheckRollup":[{"__typename":"CheckRun","conclusion":"SUCCESS","status":"COMPLETED"}]}]"#;

#[test]
fn rollup_and_identity() {
    for (merge, check, expected) in [
        ("MERGEABLE", "SUCCESS", ("Mergeable", None)),
        (
            "CONFLICTING",
            "FAILURE",
            ("Conflicts", Some("Resolve conflicts")),
        ),
        ("MERGEABLE", "FAILURE", ("Failing", Some("Checks failed"))),
        ("MERGEABLE", "", ("Pending", Some("Waiting for checks"))),
        (
            "UNKNOWN",
            "SUCCESS",
            ("Pending", Some("GitHub is checking")),
        ),
    ] {
        let rows = parse(
            SAMPLE
                .replace("MERGEABLE", merge)
                .replace("SUCCESS", check)
                .as_bytes(),
        )
        .expect("gh");
        assert_eq!(rows.first().expect("row").status(), expected);
    }
    let draft = parse(SAMPLE.replace("false", "true").as_bytes()).expect("draft");
    assert_eq!(
        draft.first().expect("row").status(),
        ("Draft", Some("Not ready for review"))
    );
    assert!(parse(b"not json").is_err());
    assert!(parse(SAMPLE.replace("pull/7", "pull/8").as_bytes()).is_err());
}

pub(crate) fn stub(dir: &Path, body: &str) {
    use std::io::Write;
    let file = dir.join("gh");
    writeln!(fs::File::create(&file).expect("file"), "#!/bin/sh\n{body}").expect("stub");
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).expect("chmod");
}
#[test]
fn gh_failures_are_bounded_and_redacted() {
    let dir = tempfile::tempdir().expect("dir");
    let root = dir.path();
    let run = || fetch(root, Some(root.as_os_str()), Duration::from_millis(300)).err();
    assert_eq!(run(), Some("gh not installed"));
    for (body, message) in [
        ("exit 4", "Sign in with gh auth login"),
        (
            "echo 'no git remotes found' >&2; exit 1",
            "No GitHub remote",
        ),
        ("echo private >&2; exit 1", "GitHub unavailable or offline"),
        ("exec /bin/sleep 5", "GitHub timed out"),
        ("echo private", "Invalid gh response"),
    ] {
        stub(root, body);
        assert_eq!(run(), Some(message));
    }
}
