mod support;

#[cfg(test)]
mod tests {
    use std::{fs, io::Write as _, path::Path, process::Command};

    const WORK: &str = "feat/docket-dnc.37.3-split-desk";
    const CONFIG: &str = "prefix = 'docket'\nwork_branch = 'feat/docket-dnc.37.3-split-desk'\n";
    const EPIC: &str = "work_branch_epic = 'docket-dnc.37.3'\n";
    const UNTIL: &str = "work_branch_until = 'epic-close'\n";

    fn put(path: &Path, text: &str) {
        fs::File::create(path)
            .expect("fixture")
            .write_all(text.as_bytes())
            .expect("write");
    }

    fn git(root: &Path, args: &[&str], date: &str) {
        let out = Command::new("git")
            .env_clear()
            .envs(super::support::sandbox(root))
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .current_dir(root)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.org",
            ])
            .args(args)
            .output()
            .expect("git");
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    fn checkout(config: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("scratch");
        let root = dir.path();
        fs::create_dir(root.join("tickets")).expect("tickets");
        put(&root.join("docket.toml"), config);
        let date = "2026-12-10T12:00:00Z";
        git(root, &["init", "-q", "-b", "main"], date);
        git(root, &["add", "docket.toml"], date);
        git(root, &["commit", "-qm", "record branch"], date);
        git(
            root,
            &["remote", "add", "origin", "https://example.invalid/docket"],
            date,
        );
        cache_main(root, date);
        git(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
            date,
        );
        git(
            root,
            &["update-ref", &format!("refs/remotes/origin/{WORK}"), "HEAD"],
            date,
        );
        dir
    }

    fn cache_main(root: &Path, date: &str) {
        git(
            root,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            date,
        );
    }

    #[derive(serde::Deserialize)]
    struct BranchReport {
        warnings: Vec<String>,
        work_branch_epic: Option<String>,
        work_branch_until: Option<String>,
        #[serde(default)]
        release_branches: Vec<String>,
    }

    #[derive(serde::Deserialize)]
    struct CheckReport {
        valid: bool,
        #[serde(default)]
        warnings: Vec<String>,
        errors: Vec<Finding>,
    }

    #[derive(Debug, PartialEq, Eq, serde::Deserialize)]
    struct Finding {
        file: String,
        reason: String,
    }

    fn run<T: serde::de::DeserializeOwned>(root: &Path, command: &str, success: bool) -> T {
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args([command, "--json"])
            .output()
            .expect("docket");
        assert_eq!(out.status.success(), success, "{out:?}");
        serde_json::from_slice(&out.stdout).expect("JSON")
    }

    fn branch_warnings(warnings: &[String]) -> Vec<&str> {
        warnings
            .iter()
            .map(String::as_str)
            .filter(|warning| warning.starts_with("work branch "))
            .collect()
    }

    #[test]
    fn an_unrecorded_work_branch_warns_in_both_commands() {
        let dir = checkout(CONFIG);
        let expected = [format!(
            "work branch {WORK} has no epic and end condition: set work_branch_epic and work_branch_until in docket.toml"
        )];
        assert_eq!(
            run::<BranchReport>(dir.path(), "branch", true).warnings,
            expected
        );
        assert_eq!(
            branch_warnings(&run::<CheckReport>(dir.path(), "check", true).warnings),
            expected
        );
    }

    #[test]
    fn the_oldest_missing_main_commit_decides_drift_until_origin_catches_up() {
        let dir = checkout(&format!("{CONFIG}{EPIC}{UNTIL}"));
        let root = dir.path();
        let old = "2026-12-11T12:00:00Z";
        git(
            root,
            &["commit", "--allow-empty", "-qm", "the first missing commit"],
            old,
        );
        let now = jiff::Timestamp::now().to_string();
        git(
            root,
            &["commit", "--allow-empty", "-qm", "the latest commit"],
            &now,
        );
        // A local main move alone is invisible; the observation is against cached origin refs.
        assert_eq!(
            run::<BranchReport>(root, "branch", true).warnings,
            Vec::<String>::new()
        );
        cache_main(root, &now);
        let report = run::<BranchReport>(root, "branch", true);
        assert_eq!(report.work_branch_epic.as_deref(), Some("docket-dnc.37.3"));
        assert_eq!(report.work_branch_until.as_deref(), Some("epic-close"));
        let expected = [format!(
            "work branch {WORK} is 3 days behind main: merge main into it"
        )];
        assert_eq!(report.warnings, expected);
        assert_eq!(
            branch_warnings(&run::<CheckReport>(root, "check", true).warnings),
            expected
        );
        git(
            root,
            &["update-ref", &format!("refs/remotes/origin/{WORK}"), "HEAD"],
            &now,
        );
        assert_eq!(
            run::<BranchReport>(root, "branch", true).warnings,
            Vec::<String>::new()
        );
    }

    #[test]
    fn drift_counts_only_main_first_parents_and_requires_more_than_72_hours() {
        let dir = checkout(&format!("{CONFIG}{EPIC}{UNTIL}"));
        let root = dir.path();
        let old = "2026-12-10T13:00:00Z";
        git(root, &["switch", "-qc", "topic"], old);
        git(
            root,
            &["commit", "--allow-empty", "-qm", "old topic commit"],
            old,
        );
        git(root, &["switch", "-q", "main"], old);
        let merged = "2026-12-13T12:00:00Z";
        git(root, &["merge", "--no-ff", "--no-edit", "topic"], merged);
        cache_main(root, merged);
        let branches = docket_core::Repository::branches(root).expect("branches");
        let boundary = "2026-12-16T12:00:00Z".parse().expect("timestamp");
        let beyond = "2026-12-16T12:00:00.000000001Z".parse().expect("timestamp");
        assert_eq!(branches.warnings_at(root, boundary), Vec::<String>::new());
        assert_eq!(
            branches.warnings_at(root, beyond),
            [format!(
                "work branch {WORK} is 3 days behind main: merge main into it"
            )]
        );
    }

    #[test]
    fn a_declared_release_branch_never_warns() {
        let dir = checkout(&format!(
            "{CONFIG}release_branches = ['{WORK}', 'staging']\n"
        ));
        let root = dir.path();
        let date = "2026-12-11T12:00:00Z";
        git(
            root,
            &["commit", "--allow-empty", "-qm", "main moved"],
            date,
        );
        cache_main(root, date);
        let report = run::<BranchReport>(root, "branch", true);
        assert_eq!(report.release_branches, [WORK, "staging"]);
        assert_eq!(report.warnings, Vec::<String>::new());
        let check = run::<CheckReport>(root, "check", false);
        assert_eq!(branch_warnings(&check.warnings), Vec::<&str>::new());
        assert_eq!(
            check.errors,
            [Finding {
                file: "docket.toml".into(),
                reason: "the work branch must not appear in release_branches".into(),
            }]
        );
    }

    #[test]
    fn split_desk_replay_warns_on_december_fourteenth_before_main_moves() {
        let dir = checkout(&format!("{CONFIG}{EPIC}{UNTIL}"));
        let root = dir.path();
        let dec_13 = "2026-12-13T12:00:00Z";
        let dec_14 = "2026-12-14T12:00:00Z";
        let before = dec_13.parse().expect("timestamp");
        let then = dec_14.parse().expect("timestamp");
        let warnings_at = |now| {
            docket_core::Repository::branches(root)
                .expect("branches")
                .warnings_at(root, now)
        };
        assert_eq!(warnings_at(before), Vec::<String>::new());

        // As on the old split-desk branch, the close first lands on work, not main.
        git(root, &["switch", "-qc", WORK], dec_14);
        let closed = include_str!("../../docket-core/tests/fixtures/canonical.ticket")
            .replace("test-1", "docket-dnc.37.3")
            .replace("type: task", "type: epic")
            .replace("status: open", "status: closed")
            .replace("closed: null", "closed: 2026-12-14")
            .replace("close_reason: null", "close_reason: \"All slices closed\"");
        put(&root.join("tickets/docket-dnc.37.3.md"), &closed);
        git(root, &["add", "tickets"], dec_14);
        git(root, &["commit", "-qm", "close split desk"], dec_14);
        git(
            root,
            &["update-ref", &format!("refs/remotes/origin/{WORK}"), "HEAD"],
            dec_14,
        );
        git(root, &["switch", "-q", "main"], dec_14);
        fs::create_dir_all(root.join("tickets")).expect("tickets after switching back");
        let ended = [format!(
            "work branch {WORK} ended (docket-dnc.37.3 closed): open the pull request into main today"
        )];
        assert_eq!(warnings_at(then), ended);
        assert_eq!(
            branch_warnings(&run::<CheckReport>(root, "check", true).warnings),
            ended
        );
        assert_eq!(run::<BranchReport>(root, "branch", true).warnings, ended);

        // A checkout edit is not the closing merge; the warning clears only on cached main.
        put(&root.join("docket.toml"), "prefix = 'docket'\n");
        assert_eq!(warnings_at(then), ended);
        git(root, &["commit", "-qam", "return to main"], dec_14);
        cache_main(root, dec_14);
        assert_eq!(warnings_at(then), Vec::<String>::new());
    }

    #[test]
    fn a_calendar_date_ends_the_branch_at_midnight_utc() {
        let dir = checkout(&format!("{CONFIG}{EPIC}work_branch_until = 2026-12-12\n"));
        let root = dir.path();
        let branches = docket_core::Repository::branches(root).expect("branches");
        assert!(run::<CheckReport>(root, "check", true).valid);
        let before = "2026-12-11T23:59:59Z".parse().expect("timestamp");
        let then = "2026-12-12T00:00:00Z".parse().expect("timestamp");
        assert_eq!(branches.warnings_at(root, before), Vec::<String>::new());
        assert_eq!(
            branches.warnings_at(root, then),
            [format!(
                "work branch {WORK} ended (2026-12-12 reached): open the pull request into main today"
            )]
        );
    }

    #[test]
    fn check_refuses_a_draft_with_free_text_instead_of_an_end_condition() {
        let dir = checkout(&format!("{CONFIG}{EPIC}{UNTIL}"));
        put(
            &dir.path().join("docket.toml"),
            &format!("{CONFIG}{EPIC}work_branch_until = 'when ready'\n"),
        );
        let report = run::<CheckReport>(dir.path(), "check", false);
        assert!(!report.valid);
        assert_eq!(
            report.errors,
            [Finding {
                file: "docket.toml".into(),
                reason: "work_branch_until must be a YYYY-MM-DD date or epic-close".into(),
            }]
        );
    }
}
