mod support;
#[cfg(test)]
mod tests {
    use std::{fs, io::Write, process::Command};

    #[test]
    fn sent_back_history_is_not_approval() {
        let data = tempfile::tempdir().expect("data");
        let run = |args: &[&str]| {
            let result = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(data.path())
                .env("XDG_DATA_HOME", data.path())
                .envs(super::support::sandbox(data.path()))
                .args(args)
                .arg("--json")
                .output()
                .expect("pull");
            assert!(result.status.success(), "{result:?}");
            result.stdout
        };
        let list = |args: &[&str]| {
            serde_json::from_slice::<Vec<docket_core::pull::sent_back::Record>>(&run(args))
                .expect("history")
        };
        assert_eq!(list(&["pull", "sent-back"]).len(), 0);
        let url = "https://github.com/demo/app/pull/42";
        let dir = data.path().join("docket/sent-back/demo/app/42");
        fs::create_dir_all(&dir).expect("dir");
        for head in ["a".repeat(40), "b".repeat(40)] {
            writeln!(fs::File::create(dir.join(format!("{head}.json"))).expect("file"), r#"{{"pull":"{url}","head":"{head}","at":"2026-12-14T00:00:00Z","conflicts_with":"main","checks":[],"delivery":"local"}}"#).expect("fixture");
        }
        let history = list(&["pull", "sent-back", url]);
        assert_eq!(history.len(), 2);
        assert_eq!(list(&["pull", "sent-back"]), history);
        assert_eq!(
            list(&["pull", "sent-back", "https://github.com/demo/app/pull/420"]).len(),
            0
        );
        assert!(
            !serde_json::from_slice::<Decision>(&run(&["pull", "show", url]))
                .expect("decision")
                .approved
        );
    }

    #[derive(serde::Deserialize)]
    struct Decision {
        approved: bool,
        approval_store: Option<String>,
        pull: String,
        by: Option<String>,
        at: Option<String>,
        source: Option<String>,
    }

    #[test]
    fn merged_pull_with_question_approval_but_no_watch_receipt() {
        use std::os::unix::fs::PermissionsExt as _;
        let data = tempfile::tempdir().expect("checkout");
        let root = data.path();
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .expect("git")
                .success()
        );
        docket_core::Repository::init(root, "test").expect("init");
        let url = "https://github.com/demo/app/pull/42";
        let head = "a".repeat(40);
        docket_core::question::Questions::open(root)
            .expect("questions")
            .approve_pull(url.into(), &head)
            .expect("approve merged head");
        let gh = root.join("gh");
        writeln!(fs::File::create(&gh).expect("gh"),
            "#!/bin/sh\ntouch queried\necho '{{\"url\":\"{url}\",\"state\":\"MERGED\",\"headRefOid\":\"{head}\"}}'").expect("script");
        fs::set_permissions(gh, fs::Permissions::from_mode(0o755)).expect("executable");
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("XDG_DATA_HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .args(["pull", "show", url, "--json"])
            .output()
            .expect("show");
        assert!(out.status.success(), "{out:?}");
        assert!(!root.join("queried").exists());
        let result = serde_json::from_slice::<Decision>(&out.stdout).expect("json");
        assert_eq!(result.pull, url);
        assert!(!result.approved);
        assert_eq!(result.approval_store.as_deref(), Some("watch"));
    }

    #[test]
    fn verify_exact_window_approval_without_a_checkout() {
        let data = tempfile::tempdir().expect("data");
        let show = |url: &str| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(data.path())
                .env("XDG_DATA_HOME", data.path())
                .envs(super::support::sandbox(data.path()))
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
        assert_eq!(result.approval_store.as_deref(), Some("watch"));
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
