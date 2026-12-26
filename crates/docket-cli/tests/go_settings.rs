mod support;

/// docket-n0r.4: what needs the owner's Go in a project that follows its settings. Every case
/// runs `docket` against a scratch project in a temporary HOME with temporary `XDG_DATA_HOME` and
/// `XDG_CONFIG_HOME`, so no real project or settings are touched.
#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        process::{Command, Output},
    };

    const BASE: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");

    struct Scratch {
        _dir: tempfile::TempDir,
        root: PathBuf,
        project: PathBuf,
    }

    impl Scratch {
        /// A scratch project that follows its settings, with `go` saved as `scope`.
        fn new(scope: Option<&str>) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().canonicalize().unwrap();
            let project = root.join("scratch");
            fs::create_dir_all(&project).unwrap();
            fs::create_dir_all(root.join("docket")).unwrap();
            assert!(
                Command::new("git")
                    .current_dir(&project)
                    .args(["init", "-q"])
                    .status()
                    .unwrap()
                    .success()
            );
            fs::write(
                root.join("docket/projects.toml"),
                format!(
                    "[[repos]]\nkey = \"scratch\"\npath = \"{}\"\n",
                    project.display()
                ),
            )
            .unwrap();
            let scratch = Self {
                _dir: dir,
                root,
                project,
            };
            assert!(scratch.run(&["init", "--prefix", "scr"]).status.success());
            if let Some(scope) = scope {
                scratch.ok(&["settings", "change", &format!("go={scope}"), "--owner"]);
                // The starting document already says `epics`: nothing to save then.
                if scratch
                    .run(&["settings", "preview", "--owner"])
                    .status
                    .success()
                {
                    scratch.ok(&["settings", "save", "--owner"]);
                }
                // The marker is presence only; docket-n0r.10 writes it from the window.
                fs::create_dir_all(scratch.settings_dir()).unwrap();
                fs::write(scratch.settings_dir().join("follows"), "follows\n").unwrap();
            }
            scratch
        }

        fn settings_dir(&self) -> PathBuf {
            self.root
                .join(".local/share/docket/settings/projects/scratch")
        }

        fn run(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(&self.root))
                .env_remove("DOCKET_CONFIG_DIR")
                .current_dir(&self.project)
                .args(args)
                .output()
                .unwrap()
        }

        fn ok(&self, args: &[&str]) -> String {
            let mut all = args.to_vec();
            all.push("--json");
            let out = self.run(&all);
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        }

        fn ticket(&self, id: &str, kind: &str, parent: Option<&str>, visual: &str) {
            let text = BASE
                .replace("id: test-1", &format!("id: {id}"))
                .replace("type: task", &format!("type: {kind}"))
                .replace(
                    "parent: null",
                    &format!("parent: {}", parent.unwrap_or("null")),
                )
                .replace(
                    "## Visual change\nNo",
                    &format!("## Visual change\n{visual}"),
                );
            fs::write(self.project.join(format!("tickets/{id}.md")), text).unwrap();
        }

        fn ready(&self) -> Vec<String> {
            let rows: Vec<serde_json::Value> =
                serde_json::from_str(&self.ok(&["ready", "--go"])).unwrap();
            let mut ids: Vec<_> = rows
                .iter()
                .map(|row| row["id"].as_str().unwrap().to_owned())
                .collect();
            ids.sort();
            ids
        }

        fn show(&self, id: &str) -> serde_json::Value {
            serde_json::from_str(&self.ok(&["show", id])).unwrap()
        }
    }

    /// Every ticket the table needs: alone (scr-2..) and under an epic that has the owner's Go.
    fn table(s: &Scratch) {
        s.ticket("scr-1", "epic", None, "No");
        s.ticket("scr-2", "bug", None, "No");
        s.ticket("scr-3", "chore", None, "No");
        s.ticket("scr-4", "bug", None, "Yes");
        s.ticket("scr-5", "chore", None, "Yes");
        s.ticket("scr-6", "task", None, "No");
        s.ticket("scr-1.1", "bug", Some("scr-1"), "No");
        s.ticket("scr-1.2", "task", Some("scr-1"), "No");
        s.ticket("scr-1.3", "bug", Some("scr-1"), "Yes");
        s.ok(&["go", "scr-1", "--owner"]);
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn every_ticket_needs_its_own_go_even_under_an_approved_epic() {
        let s = Scratch::new(Some("every_ticket"));
        table(&s);
        assert_eq!(s.ready(), ids(&[]));
        // The owner's own Go on a child is what lets it start.
        s.ok(&["go", "scr-1.2", "--owner"]);
        assert_eq!(s.ready(), ids(&["scr-1.2"]));
    }

    #[test]
    fn epics_cover_their_tickets_and_nothing_starts_alone() {
        let s = Scratch::new(Some("epics"));
        table(&s);
        assert_eq!(s.ready(), ids(&["scr-1.1", "scr-1.2", "scr-1.3"]));
        let child = s.show("scr-1.1");
        assert_eq!(child["go_from"], "scr-1");
        assert!(child.get("started_by").is_none());
    }

    #[test]
    fn bugs_and_chores_start_alone_unless_visual_and_the_rest_wait() {
        let s = Scratch::new(Some("bugs_and_chores"));
        table(&s);
        // Alone: the plain bug and chore. A visual bug or chore and a task wait.
        // Under the approved epic everything is covered by the epic, as before.
        assert_eq!(
            s.ready(),
            ids(&["scr-1.1", "scr-1.2", "scr-1.3", "scr-2", "scr-3"])
        );
        for alone in ["scr-2", "scr-3"] {
            let row = s.show(alone);
            assert_eq!(row["started_by"], "settings", "{alone}");
            assert!(row.get("go").is_none(), "{alone}: never the owner's Go");
            assert!(row.get("go_from").is_none(), "{alone}");
        }
        for waits in ["scr-4", "scr-5", "scr-6"] {
            let row = s.show(waits);
            assert!(row.get("started_by").is_none(), "{waits}");
            assert!(row.get("go").is_none() && row.get("go_from").is_none());
        }
        // The epic's own children keep saying whose Go covers them.
        assert_eq!(s.show("scr-1.1")["go_from"], "scr-1");
    }

    #[test]
    fn a_ticket_that_started_alone_keeps_the_record_in_json_and_history() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        let ready = s.ok(&["ready", "--go"]);
        assert!(ready.contains(r#""started_by":"settings""#), "{ready}");
        assert!(!ready.contains(r#""go":"#), "{ready}");
        s.ok(&["update", "scr-2", "--status", "in_progress"]);
        let file = fs::read_to_string(s.project.join("tickets/scr-2.md")).unwrap();
        assert!(file.contains("Started by settings"), "{file}");
        assert!(!file.contains("go:"), "{file}");
        assert_eq!(s.show("scr-2")["started_by"], "settings");
    }

    #[test]
    fn the_type_is_fixed_when_the_build_starts() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        s.ticket("scr-3", "task", None, "No");
        s.ok(&["update", "scr-2", "--status", "in_progress"]);
        s.ok(&["update", "scr-3", "--status", "in_progress"]);
        // Relabelling the started task to a chore later does not make settings start it,
        // and relabelling the one that settings started does not stop it.
        s.ok(&["update", "scr-3", "--type", "chore"]);
        s.ok(&["update", "scr-2", "--type", "task"]);
        assert!(s.show("scr-3").get("started_by").is_none());
        assert_eq!(s.show("scr-2")["started_by"], "settings");
    }

    #[test]
    fn the_owners_go_still_wins_over_a_settings_start() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        s.ok(&["go", "scr-2", "--owner"]);
        let row = s.show("scr-2");
        assert!(row.get("started_by").is_none());
        assert!(row["go"]["at"].is_string());
    }

    #[test]
    fn a_project_without_the_marker_behaves_as_before() {
        let s = Scratch::new(None);
        table(&s);
        assert_eq!(s.ready(), ids(&["scr-1.1", "scr-1.2", "scr-1.3"]));
        assert!(!s.ok(&["show", "scr-2"]).contains("started_by"));
    }

    #[test]
    fn without_readable_settings_every_ticket_needs_its_go() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        assert_eq!(s.ready(), ids(&["scr-2"]));
        // Nothing readable and no last good copy: every ticket needs the owner's Go.
        for entry in fs::read_dir(s.settings_dir()).unwrap().flatten() {
            let path = entry.path();
            if path.file_name().is_some_and(|name| name == "follows") {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(&path).unwrap();
            } else {
                fs::remove_file(&path).unwrap();
            }
        }
        let versions = s.settings_dir().join("versions");
        fs::create_dir_all(&versions).unwrap();
        fs::write(versions.join("1.json"), "not json").unwrap();
        assert_eq!(s.ready(), ids(&[]));
    }
}
