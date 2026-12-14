#[cfg(test)]
mod tests {
    use std::{fs, io::Write, process::Command};

    #[derive(serde::Deserialize)]
    struct Decision {
        approved: bool,
        pull: String,
        by: Option<String>,
        at: Option<String>,
        source: Option<String>,
    }

    #[test]
    fn verify_exact_window_approval_without_a_checkout() {
        let data = tempfile::tempdir().expect("data");
        let show = |url: &str| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(data.path())
                .env("XDG_DATA_HOME", data.path())
                .args(["pull", "show", url, "--json"])
                .output()
                .expect("show")
        };
        let url = "https://github.com/demo/app/pull/42";
        let missing = show(url);
        assert!(missing.status.success(), "{missing:?}");
        assert!(
            !serde_json::from_slice::<Decision>(&missing.stdout)
                .expect("json")
                .approved
        );
        assert_eq!(fs::read_dir(data.path()).expect("data").count(), 0);
        let dir = data.path().join("docket/pulls/demo/app");
        fs::create_dir_all(&dir).expect("dir");
        let record = format!(
            r#"{{"pull":"{url}", "evidence":["{url}"], "kind":"confirm", "status":"answered", "answer":"accept", "by":"owner", "source":"window", "at":"2026-12-14T00:00:00Z", "approved":true}}"#
        );
        let write = |text: &str| {
            fs::File::create(dir.join("42.json"))
                .expect("fixture")
                .write_all(text.as_bytes())
                .expect("write");
        };
        write(&record);
        let found = show(url);
        assert!(found.status.success(), "{found:?}");
        let result = serde_json::from_slice::<Decision>(&found.stdout).expect("json");
        assert!(result.approved);
        assert_eq!(result.pull, url);
        assert_eq!(result.by.as_deref(), Some("owner"));
        assert_eq!(result.source.as_deref(), Some("window"));
        assert_eq!(result.at.as_deref(), Some("2026-12-14T00:00:00Z"));
        for bad in [
            record.replace("42", "420"),
            record.replace("owner", "agent"),
            record.replace("accept", "no"),
        ] {
            write(&bad);
            assert!(!show(url).status.success());
        }
        assert!(!show("https://github.com/demo/../pull/42").status.success());
    }
}
