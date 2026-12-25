//! The list asks only for cheap fields; checks and files are fetched per pull request
//! when its head changed or its checks have not finished.
use super::{NO_DEADLINE, SAMPLE, stub};
use std::{fs, path::Path};

const HEAD2: &str = "1111111111111111111111111111111111111111";
const DONE: &str = r#"[{"__typename":"CheckRun","name":"Tests","detailsUrl":"https://example.org/tests","conclusion":"SUCCESS","status":"COMPLETED"}]"#;
const RUNNING: &str =
    r#"[{"__typename":"CheckRun","name":"Tests","conclusion":"","status":"IN_PROGRESS"}]"#;
const FILES: &str = r#"[{"path":"tickets/test-1.15.md","changeType":"ADDED"}]"#;

/// `pr list` replies with the cheap fields of one pull request at the head in `head`;
/// `pr view` replies with the costly fields in `view` and is logged in `calls`.
fn gh(root: &Path, head: &str, checks: &str) {
    let cheap = SAMPLE
        .replace(r#""files":[],"#, "")
        .replace(super::HEAD, head);
    let (cheap, _) = cheap.split_once(r#","statusCheckRollup""#).unwrap();
    let list = format!("{cheap}}}]");
    let view = format!(r#"{{"statusCheckRollup":{checks},"files":{FILES}}}"#);
    // The stub's PATH is only the checkout, so it can use shell builtins alone.
    stub(
        root,
        &format!(
            r#"echo "$1 $2 $*" >> calls
case "$2" in
list) echo '{list}' ;;
view) echo '{view}' ;;
esac"#
        ),
    );
}

fn read(root: &Path) -> Vec<String> {
    let remote = super::super::Remote::parse(concat!("git@github", ".com:demo/alpha.git"));
    super::super::forge::fetch(
        remote.repo().unwrap(),
        root,
        Some(root.as_os_str()),
        NO_DEADLINE,
    )
    .expect("listing")
    .iter()
    .map(|p| {
        format!(
            "{} {} {:?} {:?}",
            p.number,
            p.head_ref_oid,
            p.readiness(),
            p.sources.ordered[3]
        )
    })
    .collect()
}

fn calls(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join("calls"))
        .unwrap_or_else(|_| String::new())
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn list_query_omits_checks_and_files() {
    let remote = super::super::Remote::parse(concat!("git@github", ".com:demo/alpha.git"));
    let args: Vec<_> = super::super::forge::details::list_command(remote.repo().unwrap())
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let fields = args.last().unwrap();
    assert!(!fields.contains("statusCheckRollup") && !fields.contains("files,"));
    assert!(!fields.split(',').any(|f| f == "files"));
    assert!(fields.contains("headRefOid") && fields.contains("changedFiles"));
}

#[test]
fn unchanged_head_with_finished_checks_asks_only_the_cheap_list() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, DONE);
    let first = read(root);
    assert_eq!(
        calls(root)
            .iter()
            .filter(|c| c.starts_with("pr view"))
            .count(),
        1
    );
    let second = read(root);
    let log = calls(root);
    assert_eq!(first, second);
    assert_eq!(log.iter().filter(|c| c.starts_with("pr list")).count(), 2);
    assert_eq!(
        log.iter().filter(|c| c.starts_with("pr view")).count(),
        1,
        "{log:?}"
    );
    assert!(
        first[0].contains("Mergeable") && first[0].contains("test-1.15"),
        "{first:?}"
    );
}

#[test]
fn changed_head_refetches_that_pulls_checks_and_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, DONE);
    read(root);
    gh(root, HEAD2, DONE);
    let rows = read(root);
    assert!(rows[0].contains(HEAD2), "{rows:?}");
    let views = calls(root)
        .iter()
        .filter(|c| c.starts_with("pr view"))
        .count();
    assert_eq!(views, 2);
}

#[test]
fn pending_checks_are_refetched_until_they_finish() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, RUNNING);
    assert!(read(root)[0].contains("CheckingChecks"));
    assert!(read(root)[0].contains("CheckingChecks"));
    // CI finishes with no head change: the next read must show it.
    gh(root, super::HEAD, DONE);
    assert!(read(root)[0].contains("Mergeable"));
    let views = || {
        calls(root)
            .iter()
            .filter(|c| c.starts_with("pr view"))
            .count()
    };
    assert_eq!(views(), 3);
    read(root);
    assert_eq!(views(), 3);
}

#[test]
fn a_full_reply_is_used_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    stub(root, &format!("echo \"$2\" >> calls; echo '{SAMPLE}'"));
    assert!(read(root)[0].contains("Mergeable"));
    assert_eq!(calls(root), ["list"]);
}

fn view_count(root: &Path) -> usize {
    calls(root)
        .iter()
        .filter(|c| c.starts_with("pr view"))
        .count()
}

#[test]
fn no_checks_are_refetched_until_empty_twice_then_only_the_cheap_list() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, "[]");
    read(root);
    assert_eq!(view_count(root), 1);
    read(root);
    assert_eq!(view_count(root), 2, "second empty read confirms");
    for _ in 0..3 {
        read(root);
    }
    assert_eq!(view_count(root), 2, "settled: cheap list only");
}

#[test]
fn ci_that_registers_late_still_updates() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, "[]");
    read(root);
    gh(root, super::HEAD, RUNNING);
    assert!(read(root)[0].contains("CheckingChecks"));
    gh(root, super::HEAD, DONE);
    assert!(read(root)[0].contains("Mergeable"));
    assert_eq!(view_count(root), 3);
    read(root);
    assert_eq!(view_count(root), 3, "finished checks are cached");
}

#[test]
fn head_change_after_settling_refetches() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    gh(root, super::HEAD, "[]");
    for _ in 0..3 {
        read(root);
    }
    assert_eq!(view_count(root), 2);
    gh(root, HEAD2, RUNNING);
    assert!(read(root)[0].contains("CheckingChecks"));
    assert_eq!(view_count(root), 3);
}
