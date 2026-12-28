//! The rank's inputs from loaded repositories: unblock counts, the Go clock and jobs.
#[cfg(test)]
mod tests {
    use docket_core::{
        Repository, Role,
        slots::{
            JobKind, Size,
            inputs::{go_clock, job, unblock_counts},
        },
    };
    use jiff::{Timestamp, tz::TimeZone};
    use std::{fs, io::Write, path::Path};

    const BASE: &str = include_str!("fixtures/complete.ticket");
    const MARK: &str = "{by: owner, at: 2026-12-13T01:02:03Z}";

    fn git(dir: &Path) {
        let mut git = std::process::Command::new("git");
        for (key, _) in std::env::vars_os() {
            if key.as_encoded_bytes().starts_with(b"GIT_") {
                git.env_remove(key);
            }
        }
        assert!(
            git.args(["init", "-q"])
                .current_dir(dir)
                .status()
                .expect("git")
                .success()
        );
    }

    /// A ticket `id` with frontmatter edits applied to the base fixture.
    fn ticket(id: &str, go: bool, edits: &[(&str, &str)]) -> String {
        let mut text = BASE.replace("id: test-1", &format!("id: {id}"));
        if go {
            text = text.replace(
                "close_reason: null",
                &format!("close_reason: null\ngo: {MARK}"),
            );
        }
        for (from, to) in edits {
            text = text.replace(from, to);
        }
        text
    }

    fn repo(tickets: &[(String, String)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp");
        git(dir.path());
        let folder = dir.path().join("tickets");
        fs::create_dir(&folder).expect("mkdir");
        for (id, text) in tickets {
            fs::File::create(folder.join(format!("{id}.md")))
                .expect("ticket")
                .write_all(text.as_bytes())
                .expect("write");
        }
        dir
    }

    fn blocked(id: &str, go: bool, by: &str) -> (String, String) {
        let text = ticket(
            id,
            go,
            &[("blocked_by: []", &format!("blocked_by: [{by}]"))],
        );
        (id.to_owned(), text)
    }

    #[test]
    fn first_carries_cross_project_blockers_and_stops_in_a_cycle() {
        use std::collections::BTreeMap;
        let data = tempfile::tempdir().unwrap();
        fs::File::create(data.path().join("first.json"))
            .unwrap()
            .write_all(br#"["test-1","oth-2"]"#)
            .unwrap();
        let local = repo(&[
            blocked("test-1", true, "oth-1"),
            blocked("test-2", true, "oth-2"),
        ]);
        let other = repo(&[
            blocked("oth-1", true, "test-2"),
            blocked("oth-2", true, "test-1"),
        ]);
        let roots = [local.path().to_path_buf(), other.path().to_path_buf()];
        let a = Repository::load_with(local.path(), Some(&roots)).unwrap();
        let b = Repository::load_with(other.path(), Some(&roots)).unwrap();
        let first = docket_core::first::List::read(data.path()).unwrap();
        assert_eq!(
            first.places(&[&a, &b]),
            BTreeMap::from([
                ("test-1".into(), 1),
                ("test-2".into(), 1),
                ("oth-1".into(), 1),
                ("oth-2".into(), 1),
            ])
        );
    }

    #[test]
    fn unblock_count_follows_blockers_and_holds_to_depth_three_across_projects() {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
        let closed = ticket(
            "test-11",
            false,
            &[
                ("blocked_by: []", "blocked_by: [test-1]"),
                ("status: open", "status: closed"),
                ("closed: null", "closed: 2026-12-13"),
            ],
        );
        let local = repo(&[
            ("test-1".into(), ticket("test-1", true, &[])),
            blocked("test-2", true, "test-1"),
            blocked("test-3", true, "test-2"),
            blocked("test-4", true, "test-3"),
            // Depth 4.
            blocked("test-5", true, "test-4"),
            // Children of epic test-7: parent links never count.
            (
                "test-7".into(),
                ticket("test-7", true, &[("type: task", "type: epic")]),
            ),
            (
                "test-8".into(),
                ticket("test-8", false, &[("parent: null", "parent: test-7")]),
            ),
            (
                "test-6".into(),
                ticket("test-6", true, &[("parent: null", "parent: test-7")]),
            ),
            // No Go: not counted, but followed.
            blocked("test-9", false, "test-1"),
            blocked("test-10", true, "test-9"),
            ("test-11".into(), closed),
            // Waits on test-1 through a hold.
            ("test-12".into(), ticket("test-12", false, &[])),
        ]);
        let other = repo(&[blocked("oth-1", true, "test-1")]);
        let mut holder = Repository::load(local.path()).expect("load");
        holder
            .edit_go("test-12", true, Some(Role::Owner))
            .expect("approve");
        holder
            .hold("test-12", "Wait", "test-1", "t1", &[])
            .expect("hold");
        let roots = [local.path().to_path_buf(), other.path().to_path_buf()];
        let a = Repository::load_with(local.path(), Some(&roots)).expect("load");
        let b = Repository::load_with(other.path(), Some(&roots)).expect("load");
        let counts = unblock_counts(&[&a, &b]);
        // test-2, test-3, test-4 (depth 3), test-10 (through test-9), test-12 (hold), oth-1.
        assert_eq!(counts.get("test-1"), Some(&6));
        assert_eq!(counts.get("test-2"), Some(&3));
        assert_eq!(counts.get("test-4"), Some(&1));
        assert_eq!(counts.get("test-5"), None);
        assert_eq!(counts.get("test-7"), None);
        assert_eq!(counts.get("test-8"), None);
        assert_eq!(counts.get("test-9"), Some(&1));
        // Without the other project, its waiter is gone.
        assert_eq!(unblock_counts(&[&a]).get("test-1"), Some(&5));
    }

    #[test]
    fn go_clock_and_job_inputs() {
        docket_core::herdr::isolate_client(None).expect("no live Herdr");
        let local = repo(&[
            (
                "test-1".into(),
                ticket("test-1", true, &[("priority: 2", "priority: 1")]),
            ),
            (
                "test-2".into(),
                ticket("test-2", true, &[("type: task", "type: epic")]),
            ),
            // Filed after the epic's Go: the clock starts at the filing day.
            (
                "test-3".into(),
                ticket(
                    "test-3",
                    false,
                    &[
                        ("parent: null", "parent: test-2"),
                        ("created: 2026-12-12", "created: 2026-12-14"),
                    ],
                ),
            ),
            // Filed before it: the clock starts at the epic's Go.
            (
                "test-4".into(),
                ticket("test-4", false, &[("parent: null", "parent: test-2")]),
            ),
            ("test-5".into(), ticket("test-5", false, &[])),
        ]);
        let repo = Repository::load(local.path()).expect("load");
        let repos = [&repo];
        let utc = TimeZone::UTC;
        let mark: Timestamp = "2026-12-13T01:02:03Z".parse().expect("mark");
        let filed: Timestamp = "2026-12-14T00:00:00Z".parse().expect("day");
        assert_eq!(go_clock(&repos, "test-1", &utc), Some(mark));
        assert_eq!(go_clock(&repos, "test-3", &utc), Some(filed));
        let eastern = TimeZone::fixed(jiff::tz::offset(-5));
        let filed_east: Timestamp = "2026-12-14T05:00:00Z".parse().expect("day");
        assert_eq!(go_clock(&repos, "test-3", &eastern), Some(filed_east));
        assert_eq!(go_clock(&repos, "test-4", &utc), Some(mark));
        assert_eq!(go_clock(&repos, "test-5", &utc), None);

        let counts = [("test-1".to_owned(), 2)].into_iter().collect();
        let built = job(&repos, "test-1", JobKind::FixRound, None, &counts, &utc).expect("job");
        assert_eq!(built.project, "test");
        assert_eq!(built.priority, 1);
        assert_eq!(built.size, Size::Medium);
        assert_eq!(built.go_at, mark);
        assert_eq!(built.unblocks, 2);
        let sized = job(
            &repos,
            "test-4",
            JobKind::New,
            Some(Size::Small),
            &counts,
            &utc,
        )
        .expect("job");
        assert_eq!((sized.size, sized.unblocks), (Size::Small, 0));
        assert!(job(&repos, "test-5", JobKind::New, None, &counts, &utc).is_none());
    }
}
