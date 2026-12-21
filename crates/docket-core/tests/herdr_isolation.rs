#[cfg(test)]
mod tests {
    use docket_core::{herdr, question::delivery::Wake, slots::JobKind};

    #[test]
    fn a_snapshot_without_a_recording_client_does_not_resolve_hc() {
        let error = herdr::snapshot().expect_err("Herdr needs a fixture in a test");
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[test]
    #[should_panic(expected = "test notice requires a recording hc")]
    fn a_notice_without_a_recording_client_fails_the_test() {
        let notice = Wake::Granted {
            ticket: "app-1".into(),
            job: JobKind::New,
            start_by: "18:44".into(),
        };
        drop(notice.send("t900".into()));
    }
}
