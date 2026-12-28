mod fixtures;
mod support;

/// `docket settings` against a scratch project in a temporary HOME. Every path comes from the
/// sandbox (`HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`), so the real settings are never touched.
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::IgnoredAny;
    use std::{
        fs,
        io::Write as _,
        path::{Path, PathBuf},
        process::{Command, Output},
    };

    /// Every field any `docket settings --json` answer carries; a command fills a few.
    #[derive(Debug, Default, Deserialize)]
    #[serde(default)]
    struct Out {
        phase: Option<String>,
        saved: Option<bool>,
        saved_version: Option<u32>,
        existing: Option<bool>,
        changed_elsewhere: Option<bool>,
        base_version: Option<u32>,
        restores: Option<u32>,
        in_force: Option<String>,
        needs: Option<String>,
        source: Option<String>,
        settings_version: Option<u32>,
        path: Option<PathBuf>,
        follows_settings: Option<bool>,
        template: Option<Template>,
        settings: Vec<Row>,
        stricter: Vec<Line>,
        looser: Vec<Line>,
        last_good: Option<Good>,
        unsaved: Option<IgnoredAny>,
        effects: Option<Effects>,
    }

    #[derive(Debug, Deserialize)]
    struct Template {
        name: String,
    }

    #[derive(Debug, Deserialize)]
    struct Row {
        setting: String,
        value: String,
        template_value: String,
        changed: bool,
    }

    #[derive(Debug, Deserialize)]
    struct Line {
        setting: String,
        after: String,
    }

    #[derive(Debug, Deserialize)]
    struct Good {
        version: u32,
        age_seconds: i64,
    }

    #[derive(Debug, Deserialize)]
    struct Effects {
        enforced: bool,
    }

    #[derive(Debug, Deserialize)]
    struct Entry {
        version: u32,
        at: String,
        by: String,
        why: Option<String>,
        restores: Option<u32>,
    }

    #[derive(Deserialize)]
    struct Guard {
        owner_commands: Vec<String>,
    }

    #[derive(Deserialize)]
    struct Copy {
        format: u32,
        values: Approve,
    }

    #[derive(Deserialize)]
    struct Approve {
        approve: String,
    }

    fn put(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
        fs::File::create(path)
            .unwrap()
            .write_all(bytes.as_ref())
            .unwrap();
    }

    #[test]
    fn ticket_rules_set_show_and_clear_are_scoped_to_one_ticket() {
        use docket_core::rules::exception::{Actor, Exception};
        #[derive(Deserialize)]
        struct Created {
            id: String,
        }
        #[derive(Deserialize)]
        struct Rules {
            exceptions: Vec<Exception>,
        }
        let s = Scratch::new();
        fs::create_dir_all(s.project_dir()).unwrap();
        put(s.project_dir().join("follows"), b"follows\n");
        s.save(&["review=risky"]);
        let new_ticket = || {
            let result = s.run(&["new", "Test ticket", "--body", super::fixtures::proposal()]);
            assert!(result.status.success(), "{result:?}");
            serde_json::from_slice::<Created>(&result.stdout)
                .unwrap()
                .id
        };
        let id = new_ticket();
        let other = new_ticket();
        let loose = ["ticket-rules", "set", &id, "approve=never"];
        assert!(
            s.refused(&loose)
                .contains("Only the owner can make this rule looser.")
        );
        for args in [
            vec!["ticket-rules", "set", &id, "approve=never", "--owner"],
            vec!["ticket-rules", "set", &id, "review=always"],
        ] {
            let result = s.run(&args);
            assert!(result.status.success(), "{result:?}");
        }
        let show = |id| {
            let result = s.run(&["ticket-rules", "show", id]);
            assert!(result.status.success(), "{result:?}");
            serde_json::from_slice::<Rules>(&result.stdout)
                .unwrap()
                .exceptions
        };
        assert_eq!(
            show(&id).iter().map(|e| e.by).collect::<Vec<_>>(),
            [Actor::Agent, Actor::Owner]
        );
        assert_eq!(show(&other), []);
        let clear = ["ticket-rules", "clear", &id, "approve", "--owner"];
        assert!(s.run(&clear).status.success());
        assert_eq!(show(&id).len(), 1);
    }

    struct Scratch {
        _dir: tempfile::TempDir,
        root: PathBuf,
        project: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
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
                root.join("docket/projects.toml"),
                format!(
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
            scratch
        }

        fn run(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .envs(super::support::sandbox(&self.root))
                .env_remove("DOCKET_CONFIG_DIR")
                .current_dir(&self.project)
                .args(args)
                .arg("--json")
                .output()
                .unwrap()
        }

        fn ok(&self, args: &[&str]) -> Out {
            let out = self.run(args);
            assert!(out.status.success(), "{args:?}: {out:?}");
            serde_json::from_slice(&out.stdout).unwrap()
        }

        fn refused(&self, args: &[&str]) -> String {
            let out = self.run(args);
            assert!(!out.status.success(), "{args:?} should be refused: {out:?}");
            String::from_utf8(out.stderr).unwrap()
        }

        fn history(&self) -> Vec<Entry> {
            serde_json::from_slice(&self.run(&["settings", "history"]).stdout).unwrap()
        }

        fn data(&self) -> PathBuf {
            self.root.join(".local/share/docket")
        }

        fn project_dir(&self) -> PathBuf {
            self.data().join("settings/projects/scratch")
        }

        /// Stage, preview and save in one go.
        fn save(&self, edits: &[&str]) -> Out {
            let mut args = vec!["settings", "change"];
            args.extend(edits);
            args.push("--owner");
            self.ok(&args);
            self.ok(&["settings", "preview", "--owner"]);
            self.ok(&["settings", "save", "--owner"])
        }
    }

    fn setting<'a>(out: &'a Out, name: &str) -> &'a Row {
        out.settings.iter().find(|row| row.setting == name).unwrap()
    }

    fn files(root: &Path) -> Vec<(String, Vec<u8>)> {
        let mut found = Vec::new();
        let mut stack = vec![root.to_owned()];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    found.push((
                        path.strip_prefix(root).unwrap().display().to_string(),
                        fs::read(&path).unwrap(),
                    ));
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn change_preview_save_restore_and_history_on_a_scratch_project() {
        let s = Scratch::new();
        let shown = s.ok(&["settings", "show"]);
        assert_eq!(shown.phase.as_deref(), Some("viewing"));
        assert_eq!(shown.saved_version, Some(0));
        assert_eq!(shown.template.as_ref().unwrap().name, "production");
        assert_eq!(shown.follows_settings, Some(false));
        assert_eq!(setting(&shown, "approve").value, "always");
        assert!(!setting(&shown, "approve").changed);

        s.ok(&["settings", "change", "approve=risky", "--owner"]);
        let preview = s.ok(&["settings", "preview", "--owner"]);
        assert_eq!(preview.stricter.len(), 0);
        assert_eq!(preview.looser[0].setting, "approve");
        assert!(!preview.effects.unwrap().enforced);
        let saved = s.ok(&["settings", "save", "--why", "trial", "--owner"]);
        assert_eq!(saved.saved_version, Some(1));

        let shown = s.ok(&["settings", "show"]);
        let approve = setting(&shown, "approve");
        assert_eq!((approve.value.as_str(), approve.changed), ("risky", true));
        assert_eq!(
            approve.template_value, "always",
            "the template's value shows beside it"
        );

        s.ok(&["settings", "change", "approve=always", "--owner"]);
        let preview = s.ok(&["settings", "preview", "--owner"]);
        assert_eq!(preview.stricter[0].after, "always");
        s.ok(&["settings", "save", "--why", "tighten", "--owner"]);

        let preview = s.ok(&["settings", "restore", "1", "--owner"]);
        assert_eq!(preview.restores, Some(1));
        let saved = s.ok(&["settings", "save", "--why", "back", "--owner"]);
        assert_eq!(saved.saved_version, Some(3));

        let history = s.history();
        assert_eq!(history.len(), 3);
        for (entry, (version, why)) in
            history
                .iter()
                .zip([(1, "trial"), (2, "tighten"), (3, "back")])
        {
            assert_eq!(entry.version, version);
            assert_eq!(
                (entry.by.as_str(), entry.why.as_deref()),
                ("owner", Some(why))
            );
            assert!(entry.at.parse::<jiff::Timestamp>().is_ok());
        }
        assert_eq!(history[2].restores, Some(1));
        let shown = s.ok(&["settings", "show"]);
        assert_eq!(setting(&shown, "approve").value, "risky");
    }

    #[test]
    fn install_can_be_turned_off_and_restored_from_history() {
        let s = Scratch::new();
        let shown = s.ok(&["settings", "show"]);
        let install = shown.settings.iter().find(|row| row.setting == "install");
        assert_eq!(install.map(|row| row.value.as_str()), Some("always"));

        s.ok(&["settings", "change", "install=never", "--owner"]);
        let preview = s.ok(&["settings", "preview", "--owner"]);
        assert!(preview.stricter.is_empty());
        assert_eq!(preview.looser.len(), 1);
        assert_eq!(preview.looser[0].setting, "install");
        assert_eq!(preview.looser[0].after, "never");
        s.ok(&["settings", "save", "--owner"]);
        let shown = s.ok(&["settings", "show"]);
        let install = setting(&shown, "install");
        assert_eq!(install.value, "never");
        assert_eq!(install.template_value, "always");
        assert!(install.changed);

        s.save(&["install=template"]);
        let shown = s.ok(&["settings", "show"]);
        assert!(!setting(&shown, "install").changed);
        s.ok(&["settings", "restore", "1", "--owner"]);
        s.ok(&["settings", "save", "--owner"]);
        assert_eq!(s.history()[2].restores, Some(1));
        assert_eq!(
            setting(&s.ok(&["settings", "show"]), "install").value,
            "never"
        );
    }

    #[test]
    fn every_command_that_changes_settings_is_owner_only_except_the_rule_copy() {
        let s = Scratch::new();
        for args in [
            &["settings", "change", "approve=never"][..],
            &["settings", "preview"],
            &["settings", "save"],
            &["settings", "discard"],
            &["settings", "restore", "1"],
            &[
                "settings",
                "connect",
                "ssh://git@example.test/private",
                "studio",
            ],
            &["settings", "sync"],
            &["settings", "resolve", "1", "approve", "first"],
            &["settings", "local", "approve=always"],
            &["settings", "local", "--save"],
            &["settings", "resolve", "approve", "mine"],
            &["settings", "template-update"],
        ] {
            assert!(s.refused(args).contains("--owner"), "{args:?}");
        }
        assert!(
            !s.data().join("settings").exists(),
            "a refusal writes nothing"
        );
        // The build start's copy is the exception the spec names.
        assert_eq!(s.ok(&["settings", "rule-copy", "scr-1"]).saved, Some(true));
        let out = s.run(&["guard", "paths"]);
        let guard: Guard = serde_json::from_slice(&out.stdout).unwrap();
        for command in [
            "settings change",
            "settings preview",
            "settings save",
            "settings discard",
            "settings restore",
            "settings connect",
            "settings sync",
            "settings resolve",
            "settings local",
            "settings template-update",
        ] {
            assert!(
                guard.owner_commands.iter().any(|c| c == command),
                "{command} is marked owner-only"
            );
        }
        for command in [
            "settings rule-copy",
            "settings show",
            "settings history",
            "settings sync-status",
        ] {
            assert!(!guard.owner_commands.iter().any(|c| c == command));
        }
    }

    #[test]
    fn a_save_without_a_current_preview_is_refused() {
        let s = Scratch::new();
        s.ok(&["settings", "change", "approve=never", "--owner"]);
        assert!(
            s.refused(&["settings", "save", "--owner"])
                .contains("preview")
        );
        s.ok(&["settings", "preview", "--owner"]);
        s.ok(&["settings", "change", "review=never", "--owner"]);
        assert!(
            s.refused(&["settings", "save", "--owner"])
                .contains("preview")
        );
        assert!(!s.project_dir().join("versions").exists());
        assert_eq!(
            s.ok(&["settings", "discard", "--owner"]).phase.as_deref(),
            Some("viewing")
        );
        assert!(s.ok(&["settings", "show"]).unsaved.is_none());
    }

    #[test]
    fn a_save_after_another_machine_saved_exits_1_with_a_new_preview_and_writes_nothing() {
        let s = Scratch::new();
        s.ok(&["settings", "change", "approve=risky", "--owner"]);
        s.ok(&["settings", "preview", "--owner"]);
        // A version arrives from another machine in between.
        let other = Scratch::new();
        other.save(&["go=every_ticket"]);
        fs::create_dir_all(s.project_dir().join("versions")).unwrap();
        fs::copy(
            other.project_dir().join("versions/1.json"),
            s.project_dir().join("versions/1.json"),
        )
        .unwrap();
        let out = s.run(&["settings", "save", "--owner"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let new: Out = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            (new.saved, new.changed_elsewhere, new.base_version),
            (Some(false), Some(true), Some(1))
        );
        assert_eq!(s.history().len(), 1);
        assert_eq!(
            s.ok(&["settings", "save", "--owner"]).saved_version,
            Some(2)
        );
    }

    #[test]
    fn unreadable_settings_show_the_last_good_copy_and_nothing_saves() {
        let s = Scratch::new();
        s.save(&["approve=risky"]);
        put(s.project_dir().join("versions/1.json"), "not json");
        let shown = s.ok(&["settings", "show"]);
        assert_eq!(shown.phase.as_deref(), Some("cant_read"));
        assert_eq!(shown.in_force.as_deref(), Some("last_good"));
        let good = shown.last_good.as_ref().unwrap();
        assert_eq!(good.version, 1);
        assert!(good.age_seconds >= 0);
        assert_eq!(setting(&shown, "approve").value, "risky");
        for args in [
            &["settings", "change", "review=never", "--owner"][..],
            &["settings", "preview", "--owner"],
            &["settings", "save", "--owner"],
            &["settings", "restore", "1", "--owner"],
        ] {
            assert!(s.refused(args).contains("can't be read"), "{args:?}");
        }
        // No last good copy either: everything needs Approve, and a build gets no copy.
        fs::remove_file(s.project_dir().join("last-good.json")).unwrap();
        let shown = s.ok(&["settings", "show"]);
        assert_eq!(shown.in_force.as_deref(), Some("everything_needs_approve"));
        let copy = s.ok(&["settings", "rule-copy", "scr-2"]);
        assert_eq!(
            (copy.saved, copy.needs.as_deref()),
            (Some(false), Some("approve"))
        );
        assert!(!s.data().join("rule-copies/scratch/scr-2.json").exists());
    }

    #[test]
    fn the_rule_copy_is_saved_once_under_the_data_folder_never_in_a_work_folder() {
        let s = Scratch::new();
        let first = s.ok(&["settings", "rule-copy", "scr-1"]);
        assert_eq!((first.saved, first.settings_version), (Some(true), Some(0)));
        assert_eq!(first.source.as_deref(), Some("starting_template"));
        let path = first.path.unwrap();
        assert_eq!(path, s.data().join("rule-copies/scratch/scr-1.json"));
        let copy: Copy = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!((copy.format, copy.values.approve.as_str()), (1, "always"));
        s.save(&["approve=never"]);
        let again = s.ok(&["settings", "rule-copy", "scr-1"]);
        assert_eq!((again.saved, again.existing), (Some(false), Some(true)));
        let copy: Copy = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            copy.values.approve, "always",
            "the build keeps the rules it started with"
        );
        assert!(
            files(&s.project)
                .iter()
                .all(|(f, _)| !f.contains("rule-copy") && !f.contains("settings"))
        );
        assert!(
            s.refused(&["settings", "rule-copy", "../x"])
                .contains("usable")
        );
    }

    #[test]
    fn a_project_not_in_the_registry_is_refused_and_nothing_is_written() {
        let s = Scratch::new();
        fs::remove_file(s.root.join("docket/projects.toml")).unwrap();
        assert!(
            s.refused(&["settings", "show"])
                .contains("not in your project settings")
        );
        assert!(!s.data().exists());
    }

    #[test]
    fn show_and_history_write_nothing() {
        let s = Scratch::new();
        s.save(&["approve=risky"]);
        let before = files(&s.root.join(".local"));
        s.ok(&["settings", "show"]);
        s.history();
        assert_eq!(before, files(&s.root.join(".local")));
    }

    #[test]
    fn help_names_the_owner_flag_and_the_choices() {
        let dir = tempfile::tempdir().unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_docket"))
            .envs(super::support::sandbox(dir.path()))
            .args(["settings", "change", "--help"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let help = String::from_utf8(out.stdout).unwrap();
        assert!(help.contains("--owner") && help.contains("approve (always|risky|never)"));
        assert!(help.contains("install (always|risky|never)"));
    }
}
