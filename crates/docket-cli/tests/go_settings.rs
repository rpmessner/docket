mod support;

/// docket-n0r.4: what needs the owner's Go in a project that follows its settings. Every case
/// runs `docket` against a scratch project in a temporary HOME with temporary `XDG_DATA_HOME` and
/// `XDG_CONFIG_HOME`, so no real project or settings are touched.
#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        process::{Command, Output},
    };

    const BASE: &str = include_str!("../../docket-core/tests/fixtures/complete.ticket");

    #[derive(serde::Deserialize)]
    struct Row {
        #[serde(default)]
        id: String,
        go: Option<GoRow>,
        go_from: Option<String>,
        started_by: Option<String>,
    }

    #[derive(serde::Deserialize)]
    struct GoRow {
        at: Option<String>,
    }

    /// Write through a temp file, as the product does.
    fn put(path: &Path, text: &str) {
        let dir = path.parent().unwrap();
        let mut file = tempfile::NamedTempFile::new_in(dir).unwrap();
        std::io::Write::write_all(&mut file, text.as_bytes()).unwrap();
        file.persist(path).unwrap();
    }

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
            put(
                &root.join("docket/projects.toml"),
                &format!(
                    "[[repos]]\nkey = \"scratch\"\npath = \"{}\"\n",
                    project.display()
                ),
            );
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
                put(&scratch.settings_dir().join("follows"), "follows\n");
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
            put(&self.project.join(format!("tickets/{id}.md")), &text);
        }

        fn ready(&self) -> Vec<String> {
            let rows: Vec<Row> = serde_json::from_str(&self.ok(&["ready", "--go"])).unwrap();
            let mut ids: Vec<_> = rows.into_iter().map(|row| row.id).collect();
            ids.sort();
            ids
        }

        fn show(&self, id: &str) -> Row {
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
        assert_eq!(child.go_from.as_deref(), Some("scr-1"));
        assert!(child.started_by.is_none());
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
            assert_eq!(row.started_by.as_deref(), Some("settings"), "{alone}");
            assert!(row.go.is_none(), "{alone}: never the owner's Go");
            assert!(row.go_from.is_none(), "{alone}");
        }
        for waits in ["scr-4", "scr-5", "scr-6"] {
            let row = s.show(waits);
            assert!(row.started_by.is_none(), "{waits}");
            assert!(row.go.is_none() && row.go_from.is_none());
        }
        // The epic's own children keep saying whose Go covers them.
        assert_eq!(s.show("scr-1.1").go_from.as_deref(), Some("scr-1"));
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
        assert_eq!(s.show("scr-2").started_by.as_deref(), Some("settings"));
    }

    /// docket-n0r.12: the field docket-n0r.4 added is declared for the launcher.
    #[test]
    fn started_by_is_declared_in_the_ready_go_contract() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        let rows: Vec<std::collections::BTreeMap<String, Option<serde::de::IgnoredAny>>> =
            serde_json::from_str(&s.ok(&["ready", "--go"])).unwrap();
        let contract: docket_core::consumer_contract::Contract =
            serde_json::from_str(docket_core::consumer_contract::JSON).unwrap();
        let declared = contract.launcher_fields.get("ready --go").unwrap();
        assert!(
            declared.iter().any(|key| key == "started_by"),
            "{declared:?}"
        );
        assert!(rows.iter().any(|row| row.contains_key("started_by")));
        for key in rows.iter().flat_map(|row| row.keys()) {
            assert!(declared.contains(key), "ready --go emits undeclared {key}");
        }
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
        assert!(s.show("scr-3").started_by.is_none());
        assert_eq!(s.show("scr-2").started_by.as_deref(), Some("settings"));
    }

    #[test]
    fn the_owners_go_still_wins_over_a_settings_start() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        s.ok(&["go", "scr-2", "--owner"]);
        let row = s.show("scr-2");
        assert!(row.started_by.is_none());
        assert!(row.go.is_some_and(|go| go.at.is_some()));
    }

    impl Scratch {
        fn started_alone(&self) -> PathBuf {
            self.root
                .join(".local/share/docket/settings/started-alone/scratch")
        }

        /// Let `docket remote` see the project, with a build roster that has no builds.
        fn remote_ready(&self) {
            use std::os::unix::fs::PermissionsExt;
            put(
                &self.root.join("docket/config.toml"),
                &format!("repos = [{:?}]\n", self.project),
            );
            let hc = self.root.join("hc");
            put(&hc, "#!/bin/sh\necho '{\"terminals\":[]}'\n");
            fs::set_permissions(&hc, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn remote(&self, verb: &str, payload: &[u8]) -> Vec<u8> {
            use std::io::Write;
            let mut child = Command::new(env!("CARGO_BIN_EXE_docket"))
                .env_clear()
                .envs(super::support::sandbox(&self.root))
                .env("PATH", format!("{}:/usr/bin:/bin", self.root.display()))
                .current_dir(&self.root)
                .args(["remote", verb])
                .args((verb == "act").then_some("--owner"))
                .arg("--json")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(payload).unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success(), "{verb}: {out:?}");
            out.stdout
        }

        fn overview(&self) -> docket_core::remote::Overview {
            let lookup: &[String] = &[];
            let bytes = serde_json::to_vec(&docket_core::remote::Lookup {
                v: 1,
                read: "overview",
                lookup,
            })
            .unwrap();
            serde_json::from_slice(&self.remote("snapshot", &bytes)).unwrap()
        }
    }

    #[test]
    fn a_settings_start_is_nobodys_go_in_the_remote_rows() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        s.ticket("scr-6", "task", None, "No");
        assert_eq!(s.ready(), ids(&["scr-2"]));
        s.remote_ready();
        let data = s.overview();
        let sections = &data.projects[0].sections;
        let work = sections.go.rows.as_ref().unwrap();
        assert!(work.iter().any(|w| w.id == "scr-2"));
        for row in work {
            assert!(
                row.approved_by.is_none(),
                "{}: {:?}",
                row.id,
                row.approved_by
            );
        }
    }

    #[test]
    fn the_owners_go_through_the_remote_batch_path_wins_after_a_settings_start() {
        use docket_core::remote::{Args, Outcome, Receipt, Request};
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        assert_eq!(s.show("scr-2").started_by.as_deref(), Some("settings"));
        s.remote_ready();
        let data = s.overview();
        let project = &data.projects[0];
        let request = Request {
            v: 1,
            store: data.store.clone(),
            id: docket_core::remote::random_id().unwrap(),
            project: project.key.clone(),
            target: "scr-2".into(),
            version: project.sections.approvals.as_ref().unwrap().version.clone(),
            op: "mark_go".into(),
            args: Args::Empty {},
        };
        let receipt: Receipt =
            serde_json::from_slice(&s.remote("act", &serde_json::to_vec(&request).unwrap()))
                .unwrap();
        assert!(
            matches!(receipt.outcome, Outcome::Confirmed { .. }),
            "{receipt:?}"
        );
        let row = s.show("scr-2");
        assert!(row.go.is_some_and(|go| go.at.is_some()));
        assert!(row.started_by.is_none());
        assert!(row.go_from.is_none());
    }

    #[test]
    fn the_started_alone_record_sits_under_a_guarded_settings_path() {
        #[derive(serde::Deserialize)]
        struct Paths {
            settings: Vec<PathBuf>,
        }
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-2", "bug", None, "No");
        s.ok(&["update", "scr-2", "--status", "in_progress"]);
        let marker = s.started_alone().join("scr-2");
        assert!(marker.is_file(), "{marker:?}");
        let paths: Paths = serde_json::from_str(&s.ok(&["guard", "paths"])).unwrap();
        assert!(
            paths.settings.iter().any(|dir| marker.starts_with(dir)),
            "{marker:?} not under {:?}",
            paths.settings
        );
    }

    #[test]
    fn a_marker_for_a_ticket_settings_never_started_keeps_nothing_going() {
        let s = Scratch::new(Some("bugs_and_chores"));
        s.ticket("scr-6", "task", None, "No");
        s.ticket("scr-7", "task", None, "No");
        fs::create_dir_all(s.started_alone()).unwrap();
        // An open task with a marker is not ready, and an in-progress task whose marker
        // names a type that never starts alone is not kept going by it.
        put(
            &s.started_alone().join("scr-6"),
            "bug\n2026-12-01T00:00:00Z\n",
        );
        put(
            &s.started_alone().join("scr-7"),
            "task\n2026-12-01T00:00:00Z\n",
        );
        assert_eq!(s.ready(), ids(&[]));
        s.ok(&["update", "scr-7", "--status", "in_progress"]);
        assert!(s.show("scr-7").started_by.is_none());
        // An empty or unreadable record keeps nothing going either.
        put(&s.started_alone().join("scr-7"), "");
        assert!(s.show("scr-7").started_by.is_none());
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
        put(&versions.join("1.json"), "not json");
        assert_eq!(s.ready(), ids(&[]));
    }
}
