#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        slots::{JobKind, Size, inputs::card_job},
    };
    use jiff::{Timestamp, tz::TimeZone};
    use std::io::Write as _;

    #[test]
    fn card_rank_uses_priority_and_filing_day_not_a_legacy_mark() {
        const BASE: &str = include_str!("fixtures/complete.ticket");
        let dir = tempfile::tempdir().expect("scratch");
        let folder = dir.path().join("tickets");
        std::fs::create_dir(&folder).expect("tickets");
        let text = BASE.replace("priority: 2", "priority: 1").replace(
            "close_reason: null",
            "close_reason: null\ngo: {by: owner, at: 2026-12-13T01:02:03Z}",
        );
        std::fs::File::create(folder.join("test-1.md"))
            .expect("ticket")
            .write_all(text.as_bytes())
            .expect("write");
        let repo = Repository::load(dir.path()).expect("load");
        let ticket = repo.get("test-1").expect("card");
        let job = card_job(&repo, ticket, JobKind::FixRound, &TimeZone::UTC).expect("job");
        assert_eq!(job.ticket, "test-1");
        assert_eq!(job.project, "test");
        assert_eq!(job.priority, 1);
        assert_eq!(job.kind, JobKind::FixRound);
        assert_eq!(job.size, Size::Medium);
        assert_eq!(
            job.go_at,
            "2026-12-12T00:00:00Z".parse::<Timestamp>().unwrap()
        );
        assert_eq!(job.unblocks, 0);
        assert_eq!(job.first, None);
        let eastern = TimeZone::fixed(jiff::tz::offset(-5));
        let job = card_job(&repo, ticket, JobKind::New, &eastern).expect("job");
        assert_eq!(
            job.go_at,
            "2026-12-12T05:00:00Z".parse::<Timestamp>().unwrap()
        );
    }
}
