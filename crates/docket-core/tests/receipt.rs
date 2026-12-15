#[cfg(test)]
mod tests {
    use docket_core::pull::receipt::{Verdict, validate};

    const URL: &str = "https://github.com/demo/app/pull/42";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const RECORD: &str = r#"{"version":1,"pull":"https://github.com/demo/app/pull/42","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","by":"owner","source":"window","at":"2026-12-14T00:00:00Z"}"#;

    #[test]
    fn concurrent_clicks_publish_once() {
        let dir = tempfile::tempdir().unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["remote", "add", "origin", "https://github.com/demo/app"],
        ] {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(dir.path())
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let store = docket_core::pull::receipt::Store::local(URL, dir.path(), false).unwrap();
        let start = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            let clicks: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        store.publish(HEAD).is_ok()
                    })
                })
                .collect();
            assert_eq!(
                clicks
                    .into_iter()
                    .map(|t| t.join().unwrap())
                    .filter(|ok| *ok)
                    .count(),
                1
            );
        });
        assert_eq!(store.check(HEAD), Verdict::OwnerApproved);
        assert!(store.publish(HEAD).is_err());
    }

    #[test]
    fn exact_owner_receipt() {
        assert_eq!(
            validate(URL, Some(HEAD), RECORD.as_bytes()),
            Verdict::OwnerApproved
        );
    }

    #[test]
    fn malformed_or_ambiguous_json() {
        for bad in [
            "{".into(),
            RECORD.replace("2026-12-14", "2026-02-30"),
            RECORD.replace(HEAD, "abcd"),
            RECORD.replace(HEAD, &HEAD.to_uppercase()),
            RECORD.replace('{', r#"{"extra":true,"#),
            RECORD.replace('{', r#"{"by":"agent","#),
            RECORD.replace(r#""by":"owner","#, ""),
            format!(r#"[1,"{URL}","{HEAD}","owner","window","2026-12-14T00:00:00Z"]"#),
        ] {
            assert_eq!(
                validate(URL, Some(HEAD), bad.as_bytes()),
                Verdict::Malformed,
                "{bad}"
            );
        }
    }

    #[test]
    fn old_or_future_version() {
        for version in [0, 2] {
            let record = RECORD.replacen(":1", &format!(":{version}"), 1);
            assert_eq!(
                validate(URL, Some(HEAD), record.as_bytes()),
                Verdict::UnsupportedVersion
            );
        }
    }

    #[test]
    fn stale_head() {
        assert_eq!(
            validate(URL, Some(&"b".repeat(40)), RECORD.as_bytes()),
            Verdict::Stale
        );
    }

    #[test]
    fn unavailable_head() {
        for live in [None, Some(""), Some("abcd")] {
            assert_eq!(validate(URL, live, RECORD.as_bytes()), Verdict::Unavailable);
        }
    }

    #[test]
    fn exact_pull_and_owner_action_only() {
        for (from, to, reason) in [
            ("owner", "agent", Verdict::NotOwner),
            ("window", "cli", Verdict::NotWindow),
            ("42", "420", Verdict::WrongPull),
        ] {
            assert_eq!(
                validate(URL, Some(HEAD), RECORD.replace(from, to).as_bytes()),
                reason
            );
        }
        let alias = format!("{URL}/");
        assert_eq!(
            validate(&alias, Some(HEAD), RECORD.replace(URL, &alias).as_bytes()),
            Verdict::WrongPull
        );
    }
}
