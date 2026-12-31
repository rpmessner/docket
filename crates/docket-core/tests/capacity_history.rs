//! The capacity journal through a ranked read and the machine-locked writer.
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        SlotSettings,
        history::History,
        reading::{CollisionProject, Seen, read_with_collisions},
    };
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        time::Duration,
    };

    fn sample(history: &History, at: &str, total: usize) {
        let seen = Seen {
            scheduling: None,
            now: at.parse().unwrap(),
            settings: &SlotSettings {
                total,
                ..SlotSettings::default()
            },
            working: &BTreeSet::new(),
            live_builds: &BTreeMap::new(),
            running: &[],
            owner_stopped: &BTreeSet::new(),
            startable: &[],
            staying: &[],
            review: &[],
            done: &BTreeSet::new(),
            specified: &BTreeSet::new(),
            reports: &BTreeMap::new(),
            built: &BTreeSet::new(),
            coordinator: None,
        };
        let reading = read_with_collisions(
            &[],
            &seen,
            None,
            &BTreeMap::from([("docket".to_owned(), CollisionProject::default())]),
        )
        .unwrap();
        let lock = history.lock(Duration::ZERO).unwrap();
        history
            .append_capacity(&lock, &reading.capacity_snapshot.unwrap())
            .unwrap();
    }

    #[test]
    fn identical_reads_extend_the_run_until_a_gap_or_a_change() {
        let root = tempfile::tempdir().unwrap();
        let history = History::new(root.path());
        let path = root.path().join("wait-capacity/2026-12-20.runs");
        sample(&history, "2026-12-20T12:00:00Z", 3);
        let first = fs::read_to_string(&path).expect("the first run was written");
        assert_eq!(first.lines().count(), 1, "one run for the first read");
        sample(&history, "2026-12-20T12:00:03Z", 3);
        sample(&history, "2026-12-20T12:00:04Z", 3);
        assert_eq!(fs::read_to_string(&path).unwrap(), format!("{first}31"));
        sample(&history, "2026-12-20T12:00:07Z", 2);
        sample(&history, "2026-12-20T12:00:15Z", 2);
        let text = fs::read_to_string(&path).unwrap();
        let starts: Vec<&str> = text
            .lines()
            .map(|line| line.split_once('\t').unwrap().0)
            .collect();
        assert_eq!(
            starts,
            [
                "2026-12-20T12:00:00Z",
                "2026-12-20T12:00:07Z",
                "2026-12-20T12:00:15Z"
            ]
        );
    }

    #[test]
    fn the_first_write_of_each_utc_day_keeps_only_fourteen_days() {
        let root = tempfile::tempdir().unwrap();
        let history = History::new(root.path());
        let folder = root.path().join("wait-capacity");
        fs::create_dir(&folder).unwrap();
        for name in [
            "2026-12-06.runs",
            "2026-12-05.jsonl",
            "2026-12-07.runs",
            "2026-12-06.txt",
        ] {
            fs::File::create(folder.join(name)).unwrap();
        }
        sample(&history, "2026-12-20T23:59:58Z", 3);
        assert!(!folder.join("2026-12-06.runs").exists());
        assert!(!folder.join("2026-12-05.jsonl").exists());
        assert!(folder.join("2026-12-07.runs").exists());
        assert!(folder.join("2026-12-06.txt").exists());
        let reintroduced = folder.join("2026-12-06.runs");
        fs::File::create(&reintroduced).unwrap();
        sample(&history, "2026-12-20T23:59:59Z", 3);
        assert!(reintroduced.exists(), "scan only on the day's first write");
        sample(&history, "2026-12-21T00:00:01Z", 3);
        assert!(!reintroduced.exists());
        assert!(!folder.join("2026-12-07.runs").exists());
        assert!(folder.join("2026-12-20.runs").exists());
        assert!(folder.join("2026-12-21.runs").exists());
    }
}
