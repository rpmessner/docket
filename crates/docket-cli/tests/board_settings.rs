mod support;

#[cfg(test)]
mod tests {
    use docket_core::{
        Repository,
        column::{Actor, Change, Event, Run},
    };
    use std::{fs, io::Write, path::Path, process::Command};

    fn put(path: &Path, text: &str) {
        let dir = path.parent().unwrap();
        fs::create_dir_all(dir).unwrap();
        let mut file = tempfile::NamedTempFile::new_in(dir).unwrap();
        file.write_all(text.as_bytes()).unwrap();
        file.persist(path).unwrap();
    }

    #[test]
    fn neither_inherited_approval_nor_old_settings_start_work_and_the_records_stay_intact() {
        #[derive(Debug, serde::Deserialize, PartialEq, Eq)]
        struct Row {
            id: String,
        }
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().canonicalize().unwrap();
        let project = home.join("scratch");
        fs::create_dir(&project).unwrap();
        assert!(
            Command::new("git")
                .current_dir(&project)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        let binary = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&project)
                .envs(super::support::sandbox(&home))
                .env_remove("DOCKET_CONFIG_DIR")
                .args(args)
                .output()
                .unwrap()
        };
        let run = |args: &[&str]| {
            let out = binary(args);
            assert!(out.status.success(), "{args:?}: {out:?}");
            out.stdout
        };
        run(&["init", "--prefix", "scr"]);
        put(
            &home.join("docket/projects.toml"),
            &format!("[[repos]]\nkey = 'scratch'\npath = {project:?}\n"),
        );
        run(&["settings", "change", "go=bugs_and_chores", "--owner"]);
        run(&["settings", "preview", "--owner"]);
        run(&["settings", "save", "--owner"]);
        let marker = home.join(".local/share/docket/settings/projects/scratch/follows");
        put(&marker, "follows\n");
        let old_start = home.join(".local/share/docket/settings/started-alone/scratch/scr-2");
        put(&old_start, "bug\n2026-12-01T00:00:00Z\n");
        let base = include_str!("../../docket-core/tests/fixtures/complete.ticket");
        for (id, kind, parent) in [
            ("scr-1", "epic", "null"),
            ("scr-1.1", "task", "scr-1"),
            ("scr-2", "bug", "null"),
        ] {
            let text = base
                .replace("id: test-1", &format!("id: {id}"))
                .replace("type: task", &format!("type: {kind}"))
                .replace("parent: null", &format!("parent: {parent}"));
            put(&project.join(format!("tickets/{id}.md")), &text);
        }
        let approval = project.join(".git/docket/go/scr-1");
        let mark = r#"{"by":"owner","at":"2026-12-01T00:00:00Z"}"#;
        put(&approval, mark);
        let ready = || serde_json::from_slice::<Vec<Row>>(&run(&["ready", "--json"])).unwrap();
        assert_eq!(ready(), []);
        assert!(!binary(&["ready", "--go"]).status.success());
        Repository::move_column(
            &project,
            "scr-1.1",
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
        assert_eq!(
            ready(),
            [Row {
                id: "scr-1.1".into()
            }]
        );
        assert_eq!(fs::read_to_string(approval).unwrap(), mark);
        assert_eq!(fs::read_to_string(marker).unwrap(), "follows\n");
        assert_eq!(
            fs::read_to_string(old_start).unwrap(),
            "bug\n2026-12-01T00:00:00Z\n"
        );
    }
}
