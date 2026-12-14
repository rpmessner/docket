mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{fs, io::Write, os::unix::fs::PermissionsExt, process::Command};
    #[derive(Deserialize)]
    struct Item {
        id: String,
        state: String,
        delivered: Option<bool>,
    }
    #[derive(Deserialize)]
    struct Ticket {
        id: String,
    }
    fn setup(root: &std::path::Path) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(root.join("docket")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{root:?}]\ncoordinator = 't8'"
        )
        .unwrap();
        let hc = root.join("hc");
        fs::File::create_new(&hc).unwrap().write_all(br#"#!/bin/sh
case "$1" in
ls) echo '{"terminals":[{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}]}';;
get) echo '{"address":"t8","labels":{},"name":"desk","foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"},"state":"live"}';;
send) echo "$*" >> messages; test ! -f fail || exit 1; echo '{}';;
esac
"#).unwrap();
        fs::set_permissions(hc, fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[test]
    fn blocked_ticket_and_owner_flag_boundaries() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str], ok: bool| invoke(root, "t42", args, ok);
        run(&["init", "--prefix", "app"], true);
        let task = |title: &str| {
            serde_json::from_slice::<Ticket>(&run(&["new", title], true))
                .unwrap()
                .id
        };
        let id = task("Blocked");
        let other = task("Blocker");
        run(&["dep", "add", &id, &other], true);
        let create = [
            "step",
            "create",
            "Connect display",
            "--then",
            "Check layout",
            "--ticket",
            &id,
        ];
        let s = serde_json::from_slice::<Item>(&run(&create, true)).unwrap();
        run(&["step", "withdraw", &s.id, "--owner"], false);
        run(&["step", "cannot-do", &s.id, "--reason", "Busy"], false);
        assert!(!root.join("messages").exists());
    }
    fn invoke(root: &std::path::Path, who: &str, args: &[&str], ok: bool) -> Vec<u8> {
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .env("HC_TERMINAL_ID", who)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            ok,
            "{args:?} {}",
            String::from_utf8(out.stderr).unwrap()
        );
        out.stdout
    }
    #[test]
    fn legacy_steps_copy_once_and_local_outcomes_win() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let create = || {
            serde_json::from_slice::<Item>(&run(&[
                "step",
                "create",
                "Attach drive",
                "--then",
                "Verify",
            ]))
            .unwrap()
            .id
        };
        let first = create();
        let second = create();
        fs::rename(root.join(".git/docket/steps"), root.join("steps")).unwrap();
        let legacy = root.join(format!("steps/{first}.json"));
        let original = fs::read(&legacy).unwrap();
        run(&["step", "done", &first, "--owner"]);
        let copy = || serde_json::from_slice::<Vec<String>>(&run(&["copy-records"])).unwrap();
        assert_eq!(copy(), [format!("steps/{second}.json")]);
        assert_eq!(copy(), Vec::<String>::new());
        assert_eq!(fs::read(legacy).unwrap(), original);
        let rows: Vec<Item> = serde_json::from_slice(&run(&["step", "list", "--all"])).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .any(|row| row.id == first && row.state == "done")
        );
    }
    #[test]
    fn unconfigured_repo_keeps_outcome_without_pasting() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let step = serde_json::from_slice::<Item>(&run(&[
            "step",
            "create",
            "Attach drive",
            "--then",
            "Verify",
        ]))
        .unwrap();
        writeln!(
            fs::File::create(root.join("docket/config.toml")).unwrap(),
            "coordinator = 't8'"
        )
        .unwrap();
        let result =
            serde_json::from_slice::<Item>(&run(&["step", "done", &step.id, "--owner"])).unwrap();
        assert_eq!(result.delivered, Some(false));
        assert_eq!(result.state, "done");
        assert!(!root.join("messages").exists());
    }
    #[test]
    fn evidence_and_result_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let run = |args: &[&str]| invoke(root, "t42", args, true);
        run(&["init", "--prefix", "app"]);
        let create = [
            "step",
            "create",
            "Check",
            "--then",
            "Verify",
            "--evidence",
            "guide.md",
            "--evidence",
        ];
        for bad in [
            "../outside",
            "/absolute",
            "https://example.org",
            "",
            "two\nlines",
        ] {
            invoke(root, "t42", &[&create[..], &[bad]].concat(), false);
        }
        let step: Item = serde_json::from_slice(&run(&[&create[..], &["app-1"]].concat())).unwrap();
        let show = || {
            serde_json::from_slice::<docket_core::steps::OwnerStep>(&run(&[
                "step", "show", &step.id,
            ]))
            .unwrap()
        };
        assert_eq!(show().evidence, ["guide.md", "app-1"]);
        assert_eq!(show().result, None);
        let result = "Backup complete\n42 files";
        run(&["step", "done", &step.id, "--owner", "--result", result]);
        assert_eq!(show().result.as_deref(), Some(result));
        assert!(
            fs::read_to_string(root.join("messages"))
                .unwrap()
                .contains(result)
        );
        assert!(!root.join("steps").exists());
        let path = root
            .join(".git/docket/steps")
            .join(format!("{}.json", step.id));
        writeln!(fs::File::create(path).unwrap(), r#"{{"id":"{}","repo":"app","instruction":"Check","then":"Verify","asked_by":"t42","created":"2026-01-01T00:00:00Z","state":"open"}}"#, step.id).unwrap();
        assert_eq!(show().evidence, Vec::<String>::new());
        assert_eq!(show().result, None);
        run(&["step", "done", &step.id, "--owner"]);
    }
    #[test]
    fn owner_steps() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        setup(root);
        let call = |who: &str, args: &[&str], ok: bool| invoke(root, who, args, ok);
        let run = |args: &[&str]| call("t42", args, true);
        let item = |args: &[&str]| serde_json::from_slice::<Item>(&run(args)).unwrap();
        run(&["init", "--prefix", "app"]);
        let s = item(&[
            "step",
            "create",
            "Attach drive",
            "--then",
            "Run backup",
            "--copy",
            "/mnt/backup",
        ]);
        assert_eq!(s.state, "open");
        call("t7", &["step", "withdraw", &s.id], false);
        call("t42", &["step", "done", &s.id], false);
        call(
            "t42",
            &["step", "cannot-do", &s.id, "--owner", "--reason", " "],
            false,
        );
        assert_eq!(
            item(&["step", "cannot-do", &s.id, "--owner", "--reason", "private"]).delivered,
            Some(true)
        );
        call("t42", &["step", "done", &s.id, "--owner"], false);
        assert_eq!(item(&["step", "show", &s.id]).state, "cannot_do");
        let s = item(&["step", "create", "Check theme", "--then", "Ship"]);
        assert_eq!(item(&["step", "withdraw", &s.id]).state, "withdrawn");
        let id = serde_json::from_slice::<Ticket>(&run(&["new", "Backup"]))
            .unwrap()
            .id;
        let create = [
            "step",
            "create",
            "Mount drive",
            "--then",
            "Verify",
            "--ticket",
            &id,
        ];
        let s = item(&create);
        run(&["go", &id, "--owner"]);
        let pickup = || String::from_utf8(run(&["ready", "--go"])).unwrap();
        assert!(pickup().contains("waiting_on_you"));
        assert_eq!(
            item(&["step", "done", &s.id, "--owner"]).delivered,
            Some(true)
        );
        run(&[
            "hold",
            &id,
            "--reason",
            "Check results",
            "--waits-on",
            "owner",
        ]);
        let list = || serde_json::from_slice::<Vec<Item>>(&run(&["step", "list"])).unwrap();
        assert_eq!(list().len(), 1);
        let legacy = &list()[0].id;
        assert!(pickup().contains("waiting_on_you"));
        assert_eq!(item(&["step", "done", legacy, "--owner"]).state, "done");
        assert!(list().is_empty());
        assert!(pickup().contains("waiting_for_slot"));
        assert_eq!(item(&["step", "show", legacy]).state, "done");
        run(&["update", &id, "--status", "in_progress"]);
        let started = item(&create);
        fs::File::create_new(root.join("fail")).unwrap();
        assert_eq!(
            item(&["step", "done", &started.id, "--owner"]).delivered,
            Some(false)
        );
        assert_eq!(item(&["step", "show", &started.id]).state, "done");
        call("t42", &["step", "done", &started.id, "--owner"], false);
        run(&["close", &id, "--reason", "finished"]);
        call("t42", &create, false);
        let sent = fs::read_to_string(root.join("messages")).unwrap();
        assert_eq!(sent.lines().count(), 4);
        assert!(!sent.contains("private"));
        assert!(sent.contains("docket step show"));
    }
}
