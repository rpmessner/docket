#[cfg(test)]
mod tests {
    use serde::{Deserialize, de::DeserializeOwned};
    use std::{
        fs,
        os::unix::fs::PermissionsExt as _,
        path::PathBuf,
        process::{Command, Output},
    };

    const SETTINGS: &str = "data/docket/settings";
    const SONNET: &str = "claude:claude-sonnet-5-5";

    #[derive(Debug, Deserialize, Eq, PartialEq)]
    struct Shown {
        saved: docket_core::model_defaults::Choices,
        next: Next,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq)]
    struct Next {
        builds: Resolution,
        coordinators: Resolution,
        owner_chat: Resolution,
        issue_chat: Resolution,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq)]
    struct Resolution {
        model: Option<Model>,
    }

    #[derive(Debug, Deserialize, Eq, PartialEq)]
    struct Model {
        id: String,
    }

    #[derive(Deserialize)]
    struct Guard {
        owner_commands: Vec<String>,
        settings: Vec<PathBuf>,
    }

    fn ok<T: DeserializeOwned>(result: &Output) -> T {
        assert!(
            result.status.success(),
            "{}",
            str::from_utf8(&result.stderr).unwrap()
        );
        serde_json::from_slice(&result.stdout).unwrap()
    }

    fn run(home: &tempfile::TempDir, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(home.path())
            .env("HOME", home.path())
            .env("XDG_DATA_HOME", home.path().join("data"))
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_RUNTIME_DIR", home.path().join("run"))
            .env("XDG_STATE_HOME", home.path().join("state"))
            .env("PATH", home.path())
            .args(args)
            .output()
            .unwrap()
    }

    fn machine_with_claude() -> tempfile::TempDir {
        let home = tempfile::tempdir().unwrap();
        let claude = home.path().join("claude");
        docket_platform::save_capture(&claude, b"#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(claude, fs::Permissions::from_mode(0o700)).unwrap();
        home
    }

    #[test]
    fn shows_factory_choices_without_a_repository_or_saved_record() {
        let home = tempfile::tempdir().unwrap();
        let out: Shown = ok(&run(&home, &["model-defaults", "show", "--json"]));
        assert_eq!(out.saved.builds, "openai-codex/gpt-6.2-sol");
        assert_eq!(out.saved.coordinators, "claude:claude-opus-5-5");
        assert_eq!(out.saved.chats, "automatic");
    }

    #[test]
    fn owner_set_persists_for_both_kinds_of_new_chat() {
        let home = machine_with_claude();
        let result = run(
            &home,
            &[
                "model-defaults",
                "set",
                "chats=claude:claude-sonnet-5-5",
                "--owner",
                "--json",
            ],
        );
        let out: Shown = ok(&run(&home, &["model-defaults", "show", "--json"]));
        assert_eq!(ok::<Shown>(&result), out);
        assert_eq!(out.next.owner_chat.model.unwrap().id, SONNET);
        assert_eq!(out.next.issue_chat.model.unwrap().id, SONNET);
    }

    #[test]
    fn discovers_guarded_build_models_from_the_dispatch_skill() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        let install = |name: &str, text: &str| {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            docket_platform::save_capture(&path, text.as_bytes()).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        };
        fs::create_dir_all(root.join(".agents/skills")).unwrap();
        let dispatch = root.join("shared/skills/dispatch");
        fs::create_dir_all(&dispatch).unwrap();
        std::os::unix::fs::symlink(dispatch, root.join(".agents/skills/dispatch")).unwrap();
        install(
            "agy",
            "#!/bin/sh\nprintf 'gemini-4-neon\\tGemini Neon\\n'\n",
        );
        install(
            "codex",
            "#!/bin/sh\nprintf '%s\\n' '{\"models\":[{\"slug\":\"gpt-6.2-sol\",\"visibility\":\"list\"}]}'\n",
        );
        for (harness, id) in [("agy", "agy:gemini-4-neon"), ("codex", "codex:gpt-6.2-sol")] {
            let choice = format!("builds={id}");
            let args = ["model-defaults", "set", &choice, "--owner", "--json"];
            assert!(!run(&home, &args).status.success());
            install(
                &format!("shared/pi/house-guard/{harness}-hook.py"),
                "fixture",
            );
            let out: Shown = ok(&run(&home, &args));
            assert_eq!(out.next.builds.model.unwrap().id, id);
        }
    }

    #[test]
    fn owner_chat_accepts_agy_only_with_the_house_guard_installed() {
        let home = machine_with_claude();
        let root = home.path();
        let install = |name: &str, text: &str| {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            docket_platform::save_capture(&path, text.as_bytes()).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        };
        install(
            "agy",
            "#!/bin/sh\nprintf 'gemini-4-neon-low\\tGemini Neon (Low)\\n'\n",
        );
        install("python3", "#!/bin/sh\nexit 0\n");
        let args = [
            "model-defaults",
            "set",
            "chats=agy:gemini-4-neon-low",
            "--owner",
            "--json",
        ];
        assert!(!run(&home, &args).status.success());
        fs::create_dir_all(root.join(".agents/skills")).unwrap();
        let dispatch = root.join("shared/skills/dispatch");
        fs::create_dir_all(&dispatch).unwrap();
        std::os::unix::fs::symlink(dispatch, root.join(".agents/skills/dispatch")).unwrap();
        for path in [
            "shared/pi/house-guard/agy-hook.py",
            "shared/pi/house-guard/check-file.py",
            ".claude/hooks/docket-owner.py",
            ".claude/hooks/block-dangerous-shell.sh",
            ".claude/hooks/block-sensitive-commit.sh",
        ] {
            install(path, "fixture");
        }
        let out: Shown = ok(&run(&home, &args));
        assert_eq!(out.saved.chats, "agy:gemini-4-neon-low");
        assert_eq!(
            out.next.owner_chat.model.unwrap().id,
            "agy:gemini-4-neon-low"
        );
        assert_eq!(out.next.issue_chat.model.unwrap().id, SONNET);
        let coordinator = [
            "model-defaults",
            "set",
            "coordinators=agy:gemini-4-neon-low",
            "--owner",
            "--json",
        ];
        assert!(!run(&home, &coordinator).status.success());
        for path in [
            ".claude/hooks/merge-approval.py",
            ".claude/hooks/removal-check.py",
            ".claude/hooks/hook-python.sh",
        ] {
            install(path, "fixture");
        }
        assert!(!run(&home, &coordinator).status.success());
        install(".config/docket/require-merge-approval", "");
        let out: Shown = ok(&run(&home, &coordinator));
        assert_eq!(out.saved.coordinators, "agy:gemini-4-neon-low");
        assert_eq!(
            out.next.coordinators.model.unwrap().id,
            "agy:gemini-4-neon-low"
        );
        fs::remove_file(root.join(".config/docket/require-merge-approval")).unwrap();
        let out: Shown = ok(&run(&home, &["model-defaults", "show", "--json"]));
        assert_eq!(out.saved.coordinators, "agy:gemini-4-neon-low");
        assert_eq!(out.next.coordinators.model, None);
    }

    #[test]
    fn agent_set_is_refused_without_writing_any_settings() {
        let home = tempfile::tempdir().unwrap();
        let result = run(&home, &["model-defaults", "set", "chats=automatic"]);
        assert!(!result.status.success());
        assert!(
            str::from_utf8(&result.stderr)
                .unwrap()
                .contains("Only the owner can change model defaults.")
        );
        assert!(!home.path().join(SETTINGS).exists());
        let guard: Guard = ok(&run(&home, &["guard", "paths", "--json"]));
        assert!(
            guard
                .owner_commands
                .iter()
                .any(|cmd| cmd == "model-defaults set")
        );
        assert!(guard.settings.contains(&home.path().join(SETTINGS)));
    }

    #[test]
    fn an_ineligible_role_refuses_the_entire_set() {
        let home = machine_with_claude();
        let result = run(
            &home,
            &[
                "model-defaults",
                "set",
                "chats=claude:claude-sonnet-5-5",
                "coordinators=openai-codex/gpt-6.2-sol",
                "--owner",
            ],
        );
        assert!(!result.status.success());
        assert!(!home.path().join(SETTINGS).exists());
    }
}
