mod support;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{
        fs,
        io::Write as _,
        path::Path,
        process::{Command, Output, Stdio},
    };

    #[derive(Deserialize)]
    struct Reply {
        decision: String,
        reason: Option<String>,
    }

    #[derive(Deserialize)]
    struct Report {
        errors: Vec<Finding>,
    }

    #[derive(Deserialize)]
    struct Finding {
        file: String,
    }

    fn docket(root: &Path) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
        cmd.current_dir(root).envs(super::support::sandbox(root));
        cmd
    }

    fn hook(root: &Path, payload: &str) -> Output {
        let mut child = docket(root)
            .arg("guard")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(payload.as_bytes()).unwrap();
        drop(stdin);
        child.wait_with_output().unwrap()
    }

    fn put(path: impl AsRef<Path>, text: &str) {
        fs::File::create(path)
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }

    fn stderr(out: &Output) -> &str {
        std::str::from_utf8(&out.stderr).unwrap()
    }

    fn shell(root: &Path, command: &str) -> Output {
        let command = serde_json::to_string(command).unwrap();
        hook(
            root,
            &format!(r#"{{"tool_name":"Bash","tool_input":{{"command":{command}}}}}"#),
        )
    }

    fn write_hook(root: &Path, path: &str) -> Output {
        let path = serde_json::to_string(path).unwrap();
        hook(
            root,
            &format!(r#"{{"tool_name":"Write","tool_input":{{"file_path":{path}}}}}"#),
        )
    }

    #[test]
    fn shell_rules_cover_destructive_commands_and_safe_neighbors() {
        let dir = tempfile::tempdir().unwrap();
        for (command, reason) in [
            ("git reset --hard", "git reset --hard"),
            ("git clean -dfx", "git clean with force"),
            ("git clean --force", "git clean with force"),
            ("git branch -D old", "git branch -D"),
            ("git branch -d -f old", "git branch -D"),
            ("git branch -fd old", "git branch -D"),
            ("git checkout -- .", "broad git checkout/restore"),
            ("git restore .", "broad git checkout/restore"),
            ("git push origin main", "main and master are protected"),
            (
                "git -C /tmp push origin HEAD:refs/heads/master",
                "main and master are protected",
            ),
            ("git push --all origin", "push a named feature branch"),
            ("pkill -9 -f process", "use kill <pid>"),
            ("/usr/bin/pkill --full process", "use kill <pid>"),
            ("killall process", "use kill <pid>"),
            ("rm junk", "use /usr/bin/rm"),
            (
                "env MODE=test nice -n 19 git reset --hard",
                "git reset --hard",
            ),
            ("true && (git re'set' --hard)", "git reset --hard"),
            ("printf '%s' \"$(git reset --hard)\"", "git reset --hard"),
            ("bash -lc 'rm junk'", "use /usr/bin/rm"),
            ("bash <<'EOF'\ngit reset --hard\nEOF", "git reset --hard"),
            ("find . -name junk -exec rm {} +", "use /usr/bin/rm"),
            ("r\\\nm junk", "use /usr/bin/rm"),
            ("$'\\x72m' junk", "use /usr/bin/rm"),
        ] {
            let out = shell(dir.path(), command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(reason), "{command}: {out:?}");
        }
        for command in [
            "git status",
            "git reset --soft HEAD~1",
            "git clean -nd",
            "git branch -d old",
            "git branch -f feature",
            "git checkout feature",
            "git checkout -- one.txt",
            "git restore --source HEAD one.txt",
            "git push -u origin feat/topic:feat/topic",
            "pkill -x process",
            "kill 123",
            "/usr/bin/rm disposable",
            "echo 'git reset --hard; rm junk; killall process'",
            "git commit -m 'Describe git reset --hard'",
            "command -v rm",
            "printf '%s' '--full' # pkill -f process",
            "ls -l | head -n 2",
            "tee sample <<'EOF'\ngit reset --hard\nEOF",
        ] {
            let out = shell(dir.path(), command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn the_other_harnesses_check_shell_and_file_tools() {
        let dir = repo();
        let root = dir.path();
        for (payload, code) in [
            (
                r#"{"toolName":"bash","input":{"command":"pkill -f job"}}"#,
                2,
            ),
            (r#"{"toolName":"write","input":{"path":"new.py"}}"#, 2),
            (r#"{"toolName":"edit","input":{"path":"existing.py"}}"#, 0),
            (
                r#"{"tool_name":"exec_command","tool_input":{"cmd":"rm junk"}}"#,
                2,
            ),
            (
                r#"{"tool_name":"apply_patch","tool_input":{"patch":"*** Begin Patch\n*** Add File: new.py\n+content\n*** End Patch"}}"#,
                2,
            ),
            (
                r#"{"tool_name":"apply_patch","tool_input":"*** Begin Patch\n*** Update File: existing.py\n@@\n-old\n+new\n*** End Patch"}"#,
                0,
            ),
            (
                r#"{"tool_name":"apply_patch","tool_input":{"input":"*** Begin Patch\n*** Update File: existing.py\n*** Move to: moved.py\n*** End Patch"}}"#,
                2,
            ),
            (
                r#"{"tool_name":"Read","tool_input":{"file_path":"new.py"}}"#,
                0,
            ),
            (r#"{"tool_name":"Bash","tool_input":{}}"#, 2),
            ("not JSON", 2),
        ] {
            let out = hook(root, payload);
            assert_eq!(out.status.code(), Some(code), "{payload}: {out:?}");
        }
        let uri = serde_json::to_string(&format!("file://{}/new%2Epy", root.display())).unwrap();
        let file = format!(r#"{{"toolCall":{{"name":"write_file","args":{{"Path":{uri}}}}}}}"#);
        for (payload, decision) in [
            (
                r#"{"toolCall":{"name":"run_command","args":{"CommandLine":"git push origin main"}}}"#,
                "deny",
            ),
            (
                r#"{"toolCall":{"name":"run_command","args":{"CommandLine":"git status"}}}"#,
                "allow",
            ),
            (&file, "deny"),
            (
                r#"{"toolCall":{"name":"run_command","args":{"CommandLine":42}}}"#,
                "deny",
            ),
            (
                r#"{"toolCall":{"name":"edit_file","args":{"Path":"existing.py"}}}"#,
                "allow",
            ),
        ] {
            let out = hook(root, payload);
            assert!(out.status.success(), "{out:?}");
            let response: Reply = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(response.decision, decision, "{out:?}");
            assert_eq!(response.reason.is_some(), decision == "deny", "{out:?}");
        }
    }

    #[test]
    fn guard_checks_the_checkout_named_in_the_payload() {
        let dir = repo();
        let outside = tempfile::tempdir().unwrap();
        let checkout = serde_json::to_string(dir.path()).unwrap();
        let event =
            format!(r#"{{"toolName":"edit","input":{{"path":"new.py"}},"cwd":{checkout}}}"#);
        let out = hook(outside.path(), &event);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("new.py"), "{out:?}");
        put(dir.path().join("new.py"), "# new\n");
        let event = format!(
            r#"{{"tool_name":"exec_command","tool_input":{{"cmd":"git add .","workdir":{checkout}}}}}"#
        );
        let out = hook(outside.path(), &event);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("new.py"), "{out:?}");
    }

    #[test]
    fn git_writes_cannot_share_a_batch_with_unchecked_file_creation() {
        let dir = repo();
        let root = dir.path();
        for command in [
            "touch fresh.py && git add . && git commit -m mixed",
            "printf x > fresh.py; git add -A",
            "bash -c 'touch fresh.py'; git add .",
            "git add . >fresh.py",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("run Git writes separately"),
                "{out:?}"
            );
        }
        let allowed = shell(
            root,
            "cd . && git status --short && git add . && git commit -m staged 2>&1",
        );
        assert!(allowed.status.success(), "{allowed:?}");
        git(root, &["rm", "--cached", "existing.py"]);
        let out = shell(root, "git commit -m removal && git add existing.py");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("change HEAD"), "{out:?}");
    }

    #[test]
    fn a_path_limited_commit_does_not_record_unselected_staged_python() {
        let dir = repo();
        let root = dir.path();
        put(root.join("known.txt"), "known\n");
        git(root, &["add", "known.txt"]);
        git(root, &["commit", "-qm", "known file"]);
        put(root.join("known.txt"), "edited\n");
        put(root.join("new.py"), "new\n");
        git(root, &["add", "new.py"]);
        for command in [
            "git commit -m 'only a text file' -- known.txt",
            "git commit -omtext known.txt",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        for command in [
            "git commit -m 'no paths'",
            "git commit -m --dry-run",
            "git commit -m includes --include known.txt",
            "git commit -m selects -- new.py",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("new.py"), "{command}: {out:?}");
        }
    }

    #[test]
    fn shell_text_piped_to_an_interpreter_is_checked_as_code() {
        let dir = tempfile::tempdir().unwrap();
        for command in [
            "echo git push origin main:main | bash",
            "echo 'git reset --hard' | sh",
            "printf 'git clean -fd\\n' | zsh",
            "printf -- '%s\\n' 'git reset --hard' | bash -s",
            "echo 'git push origin master' | bash",
            "sh -s <<< ' git clean -fd'",
        ] {
            let out = shell(dir.path(), command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("git ") || stderr(&out).contains("protected"),
                "{out:?}"
            );
        }
        for command in [
            "echo 'git reset --hard' | head",
            "printf '%s\\n' 'echo hello' | sh",
        ] {
            let out = shell(dir.path(), command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn malformed_antigravity_events_still_get_a_json_denial() {
        let dir = tempfile::tempdir().unwrap();
        for payload in [
            r#"{"cwd":42,"toolCall":{"name":"run_command","args":{"CommandLine":"ls"}}}"#,
            r#"{"toolCall":42}"#,
            r#"{"toolCall":null}"#,
        ] {
            let out = hook(dir.path(), payload);
            assert!(out.status.success(), "{out:?}");
            let reply: Reply = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(reply.decision, "deny", "{out:?}");
            assert!(reply.reason.is_some(), "{out:?}");
        }
    }

    #[test]
    fn conditional_cd_does_not_hide_the_checkout_git_writes_to() {
        let clean = repo();
        let dirty = repo();
        put(
            clean.path().join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        put(dirty.path().join("new.py"), "# new\n");
        let relative_path = |root: &Path| {
            let name = root.file_name().unwrap().to_str().unwrap();
            format!("../{name}")
        };
        let dirty_path = relative_path(dirty.path());
        let clean_path = relative_path(clean.path());
        for (cwd, command) in [
            (
                clean.path(),
                format!("if true; then cd {dirty_path}; fi; git add ."),
            ),
            (dirty.path(), format!("true || cd {clean_path}; git add .")),
            (dirty.path(), format!("false && cd {clean_path}\ngit add .")),
        ] {
            let out = shell(cwd, &command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("checkout is ambiguous"), "{out:?}");
        }
        let unsafe_add = shell(clean.path(), &format!("cd {dirty_path} && git add ."));
        assert_eq!(unsafe_add.status.code(), Some(2), "{unsafe_add:?}");
        let safe_add = shell(dirty.path(), &format!("cd {clean_path} && git add ."));
        assert!(safe_add.status.success(), "{safe_add:?}");
    }

    #[test]
    fn timeout_does_not_hide_the_wrapped_command() {
        let dir = repo();
        let root = dir.path();
        put(root.join("new.py"), "# new\n");
        for (command, reason) in [
            ("timeout 5 git add .", "new.py"),
            (
                "timeout --signal TERM 5 /usr/bin/git reset --hard",
                "git reset --hard",
            ),
            (
                "timeout --kill-after=1s 5s git push origin main:main",
                "main and master",
            ),
            ("timeout -vk 1s -- 5s git add .", "new.py"),
            ("timeout 2 'rm' junk", "use /usr/bin/rm"),
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(reason), "{command}: {out:?}");
        }
        let allowed = shell(root, "timeout --foreground 5 git status");
        assert!(allowed.status.success(), "{allowed:?}");
    }

    #[test]
    fn staging_a_rename_cannot_introduce_a_python_path_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        put(root.join("old.txt"), "old\n");
        fs::create_dir(root.join("scripts")).unwrap();
        fs::create_dir(root.join("other")).unwrap();
        std::os::unix::fs::symlink("other", root.join("alias.py")).unwrap();
        put(root.join("scripts/existing.py"), "# already tracked\n");
        git(root, &["add", "old.txt", "scripts"]);
        git(root, &["commit", "-qm", "seed paths"]);
        for (command, path) in [
            ("git mv old.txt added.py", "added.py"),
            ("git mv -n --no-dry-run old.txt added.py", "added.py"),
            ("git mv -f old.txt alias.py", "alias.py"),
            ("git mv -- scripts renamed", "renamed/existing.py"),
            ("git mv existing.py old.txt other/", "other/existing.py"),
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(path), "{out:?}");
        }
        for command in [
            "git mv old.txt renamed.txt",
            "git mv -n old.txt added.py",
            "git mv existing.py existing.txt",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        let out = shell(root, "git mv old.txt added.py");
        assert!(out.status.success(), "{out:?}");
        git(root, &["mv", "old.txt", "added.py"]);
        git(root, &["add", "docket.toml"]);
        let out = docket(root).arg("check").output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    #[test]
    fn protected_push_refuses_git_head_shorthand() {
        let dir = repo();
        let root = dir.path();
        let remote = tempfile::tempdir().unwrap();
        git(remote.path(), &["init", "--bare", "-q"]);
        git(
            root,
            &["remote", "add", "origin", remote.path().to_str().unwrap()],
        );
        git(root, &["branch", "-M", "main"]);
        git(root, &["branch", "master"]);
        git(
            root,
            &[
                "push",
                "origin",
                "refs/heads/main:refs/heads/main",
                "refs/heads/master:refs/heads/master",
            ],
        );
        let dry_run = Command::new("git")
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args([
                "push",
                "--dry-run",
                "--porcelain",
                "origin",
                "heads/main:heads/main",
                "heads/master:heads/master",
            ])
            .output()
            .unwrap();
        assert!(dry_run.status.success(), "{dry_run:?}");
        let refs = std::str::from_utf8(&dry_run.stdout).unwrap();
        for (refspec, resolved) in [
            ("heads/main:heads/main", "refs/heads/main:refs/heads/main"),
            (
                "heads/master:heads/master",
                "refs/heads/master:refs/heads/master",
            ),
        ] {
            assert!(refs.contains(resolved), "{dry_run:?}");
            let out = shell(root, &format!("git push origin {refspec}"));
            assert_eq!(out.status.code(), Some(2), "{refspec}: {out:?}");
            assert!(
                stderr(&out).contains("main and master are protected"),
                "{out:?}"
            );
        }
        assert!(
            shell(root, "git push origin feat/main:feat/main")
                .status
                .success()
        );
    }

    #[test]
    fn negating_dry_run_does_not_exempt_real_git_writes() {
        let dir = repo();
        let root = dir.path();
        put(root.join("new.py"), "# new\n");
        let out = shell(root, "git add -n --no-dry-run new.py");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("new.py"), "{out:?}");
        git(root, &["add", "new.py"]);
        let out = shell(root, "git commit -m sample --dry-run --no-dry-run");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("new.py"), "{out:?}");
    }

    #[test]
    fn git_add_cannot_skip_the_python_check_by_abbreviating_all() {
        let dir = repo();
        let root = dir.path();
        put(root.join("new.py"), "# new\n");
        let out = shell(root, "git add --al");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("--al"), "{out:?}");
        git(root, &["add", "--al"]);
        let out = docket(root).args(["check", "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(
            std::str::from_utf8(&out.stdout).unwrap().contains("new.py"),
            "{out:?}"
        );
    }

    #[test]
    fn indexed_patches_cannot_introduce_python_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        put(
            root.join("new.patch"),
            concat!(
                "diff --git a/new.py b/new.py\nnew file mode 100644\n",
                "--- /dev/null\n+++ b/new.py\n@@ -0,0 +1 @@\n+# new\n",
            ),
        );
        put(
            root.join("edit.patch"),
            concat!(
                "diff --git a/existing.py b/existing.py\n",
                "--- a/existing.py\n+++ b/existing.py\n@@ -1 +1 @@\n-# preexisting\n+# edited\n",
            ),
        );
        for command in [
            "git apply --cached new.patch",
            "git apply --index new.patch",
            "git apply --3way new.patch",
            "git apply -N new.patch",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("new.py"), "{command}: {out:?}");
        }
        let prefixed = shell(root, "git apply --cached --directory=scripts new.patch");
        assert_eq!(prefixed.status.code(), Some(2), "{prefixed:?}");
        assert!(stderr(&prefixed).contains("scripts/new.py"), "{prefixed:?}");
        let stdin = shell(root, "git apply --cached < new.patch");
        assert_eq!(stdin.status.code(), Some(2), "{stdin:?}");
        assert!(stderr(&stdin).contains("patch file"), "{stdin:?}");
        let batched = shell(root, "git apply new.patch && git add .");
        assert_eq!(batched.status.code(), Some(2), "{batched:?}");
        assert!(
            stderr(&batched).contains("run Git writes separately"),
            "{batched:?}"
        );
        for command in [
            "git apply new.patch",
            "git apply --check --cached new.patch",
            "git apply --cached edit.patch",
            "git apply --cached --exclude=new.py new.patch edit.patch",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["apply", "--cached", "edit.patch"]);
        git(root, &["apply", "--cached", "new.patch"]);
        let status = docket(root).args(["check", "--json"]).output().unwrap();
        let reply: Report = serde_json::from_slice(&status.stdout).unwrap();
        assert_eq!(
            reply
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["new.py"],
            "{status:?}"
        );
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        assert!(shell(root, "git apply --cached new.patch").status.success());
    }

    #[test]
    fn git_add_resolves_home_relative_paths_without_expanding_literals() {
        let dir = repo();
        let root = dir.path();
        fs::create_dir_all(root.join("project/scripts")).unwrap();
        put(root.join("project/scripts/new.py"), "# new\n");
        fs::create_dir_all(root.join("~/project/scripts")).unwrap();
        put(root.join("~/project/scripts/known.txt"), "literal tilde\n");
        let dry_run = Command::new("bash")
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(["-c", "git add --dry-run ~/project/scripts"])
            .output()
            .unwrap();
        assert!(dry_run.status.success(), "{dry_run:?}");
        assert!(
            std::str::from_utf8(&dry_run.stdout)
                .unwrap()
                .contains("project/scripts/new.py"),
            "{dry_run:?}"
        );
        for command in [
            "git add ~/project/scripts",
            "git add ~/project/'scripts'",
            "git add ~/project/scripts/new.py",
            "git -C ~/project add scripts",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("project/scripts/new.py"), "{out:?}");
        }
        let unresolved = shell(root, "git add ~another-user/project/scripts");
        assert_eq!(unresolved.status.code(), Some(2), "{unresolved:?}");
        assert!(
            stderr(&unresolved).contains("literal paths"),
            "{unresolved:?}"
        );
        for command in [
            "git add '~/project/scripts'",
            "git -C '~/project' add scripts",
            "git add \\~/project/scripts",
            "git add ~/'~/project/scripts'",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn destructive_git_long_option_abbreviations_are_blocked() {
        let dir = tempfile::tempdir().unwrap();
        for (command, reason) in [
            ("git reset --har", "git reset --hard"),
            ("git clean --for", "git clean with force"),
            ("git branch --del --for old", "git branch -D"),
            ("git branch --del -f old", "git branch -D"),
        ] {
            let out = shell(dir.path(), command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(reason), "{out:?}");
        }
        for command in [
            "git reset --sof HEAD",
            "git clean --dry-r",
            "git branch --del old",
            "git branch --for topic",
        ] {
            let out = shell(dir.path(), command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn opaque_git_index_and_mailbox_writes_require_python_opt_in() {
        let donor = repo();
        put(donor.path().join("new.py"), "# from a mailbox patch\n");
        git(donor.path(), &["add", "new.py"]);
        git(donor.path(), &["commit", "-qm", "new Python from mailbox"]);
        let mailbox = Command::new("git")
            .current_dir(donor.path())
            .envs(super::support::sandbox(donor.path()))
            .args(["format-patch", "-1", "--stdout"])
            .output()
            .unwrap();
        assert!(mailbox.status.success(), "{mailbox:?}");
        let dir = repo();
        let root = dir.path();
        fs::File::create(root.join("new.mbox"))
            .unwrap()
            .write_all(&mailbox.stdout)
            .unwrap();
        put(root.join("staged.py"), "# stage with update-index\n");
        for command in ["git am new.mbox", "git update-index --add staged.py"] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("allow_python = true"), "{out:?}");
        }
        for command in [
            "git am --abort",
            "git am --quit",
            "git am --show-current-patch=diff",
            "git update-index --refresh",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["am", "new.mbox"]);
        git(root, &["cat-file", "-e", "HEAD:new.py"]);
        git(root, &["update-index", "--add", "staged.py"]);
        let out = docket(root).args(["check", "--json"]).output().unwrap();
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["staged.py"],
            "{out:?}"
        );
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        let out = shell(root, "git am new.mbox");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        git(root, &["add", "docket.toml"]);
        git(root, &["commit", "-qm", "opt in to Python"]);
        for command in ["git am new.mbox", "git update-index --add staged.py"] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn pi_file_tools_normalize_at_paths_before_discovering_the_repo() {
        let dir = repo();
        let outside = tempfile::tempdir().unwrap();
        let root = dir.path();
        let folder = root.join("dir with space");
        fs::create_dir(&folder).unwrap();
        for (name, path, code) in [
            ("write", format!("@{}/fresh.py", root.display()), 2),
            ("edit", format!("@{}/existing.py", root.display()), 0),
            (
                "write",
                format!("{}/fresh.py", folder.display()).replace(' ', "\u{a0}"),
                2,
            ),
        ] {
            let path = serde_json::to_string(&path).unwrap();
            let payload = format!(r#"{{"toolName":"{name}","input":{{"path":{path}}}}}"#);
            let out = hook(outside.path(), &payload);
            assert_eq!(out.status.code(), Some(code), "{payload}: {out:?}");
        }
    }

    #[test]
    fn restoring_paths_from_another_tree_cannot_stage_new_python_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        git(root, &["switch", "-c", "fixture"]);
        put(root.join("newly_added.py"), "# on fixture only\n");
        put(root.join("other.txt"), "text on fixture only\n");
        git(root, &["add", "newly_added.py", "other.txt"]);
        git(root, &["commit", "-qm", "files on fixture"]);
        git(root, &["switch", "--detach", "HEAD^"]);
        put(root.join("paths.txt"), "newly_added.py\n");
        for command in [
            "git restore --staged --source=fixture -- newly_added.py",
            "git restore --staged --source=fixture .",
            "git restore --staged --source=fixture -- '*'",
            "git restore -S -s fixture '*.py'",
            "git restore --sta --sou=fixture -- newly_added.py",
            "git restore --staged --source=fixture --pathspec-from-file=paths.txt",
            "git checkout fixture -- newly_added.py",
            "git checkout fixture newly_added.py",
            "git reset fixture -- newly_added.py",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("newly_added.py"),
                "{command}: {out:?}"
            );
        }
        for command in [
            "git restore --source=fixture -- newly_added.py",
            "git restore -p existing.py",
            "git restore --staged -- existing.py",
            "git restore --staged --source=fixture -- other.txt",
            "git checkout -- existing.py",
            "git checkout -p existing.py",
            "git reset -p existing.py",
            "git checkout fixture",
            "git checkout fixture -- other.txt",
            "git reset fixture -- other.txt",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        for args in [
            &[
                "restore",
                "--staged",
                "--source=fixture",
                "--",
                "newly_added.py",
            ][..],
            &["checkout", "fixture", "--", "newly_added.py"][..],
            &["reset", "fixture", "--", "newly_added.py"][..],
        ] {
            git(root, args);
            let out = docket(root).args(["check", "--json"]).output().unwrap();
            let report: Report = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(
                report
                    .errors
                    .into_iter()
                    .map(|finding| finding.file)
                    .collect::<Vec<_>>(),
                ["newly_added.py"],
                "{out:?}"
            );
            git(root, &["restore", "--staged", "--", "newly_added.py"]);
        }
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        assert!(
            shell(root, "git checkout fixture -- newly_added.py")
                .status
                .success()
        );
        assert!(
            shell(root, "git restore -S -s fixture newly_added.py")
                .status
                .success()
        );
    }

    #[test]
    fn cherry_pick_cannot_stage_or_commit_new_python_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        git(root, &["switch", "-c", "edits"]);
        put(root.join("existing.py"), "# edit to a tracked script\n");
        git(root, &["add", "existing.py"]);
        git(root, &["commit", "-qm", "edit existing script"]);
        git(root, &["switch", "--detach", "HEAD^"]);
        git(root, &["switch", "-c", "imported"]);
        put(root.join("fixture.py"), "# Python to import\n");
        git(root, &["add", "fixture.py"]);
        git(root, &["commit", "-qm", "add script"]);
        git(root, &["switch", "--detach", "HEAD^"]);
        for command in [
            "git cherry-pick --no-commit imported",
            "git cherry-pick imported",
            "git cherry-pick -n imported^..imported",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("fixture.py"), "{command}: {out:?}");
        }
        for command in ["git cherry-pick edits", "git cherry-pick --abort"] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["cherry-pick", "--no-commit", "imported"]);
        let out = docket(root).args(["check", "--json"]).output().unwrap();
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["fixture.py"],
            "{out:?}"
        );
        git(root, &["restore", "--staged", "--", "fixture.py"]);
        fs::remove_file(root.join("fixture.py")).unwrap();
        git(root, &["cherry-pick", "imported"]);
        git(root, &["cat-file", "-e", "HEAD:fixture.py"]);
        let out = docket(root).arg("check").output().unwrap();
        assert!(out.status.success(), "{out:?}");
        git(root, &["switch", "--detach", "HEAD^"]);
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        let out = shell(root, "git cherry-pick imported");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        git(root, &["add", "docket.toml"]);
        git(root, &["commit", "-qm", "opt in to Python"]);
        assert!(shell(root, "git cherry-pick imported").status.success());
    }

    #[test]
    fn commit_and_check_require_opt_in_in_their_commit_inputs() {
        let dir = repo();
        let root = dir.path();
        put(root.join("fresh.py"), "# new\n");
        put(
            root.join("docket.toml"),
            "prefix = 'app'\n# staged without opt-in\n",
        );
        git(root, &["add", "fresh.py", "docket.toml"]);
        let check = || docket(root).args(["check", "--json"]).output().unwrap();
        let opted_in = "prefix = 'app'\nallow_python = true\n";
        put(root.join("docket.toml"), opted_in);
        let out = check();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["fresh.py"],
            "{out:?}"
        );
        let out = shell(root, "git commit -m sample");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("fresh.py"), "{out:?}");
        assert!(shell(root, "git commit -am sample").status.success());
        assert!(
            shell(root, "git commit -m sample -- docket.toml fresh.py")
                .status
                .success()
        );
        assert!(
            shell(root, "git commit --include -m sample -- docket.toml")
                .status
                .success()
        );

        git(root, &["add", "docket.toml"]);
        put(
            root.join("docket.toml"),
            "prefix = 'app'\n# unstaged without opt-in\n",
        );
        assert!(check().status.success());
        assert!(shell(root, "git commit -m sample").status.success());
        for command in [
            "git commit -am sample",
            "git commit -m sample -- fresh.py",
            "git commit -m sample -- docket.toml fresh.py",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("fresh.py"), "{out:?}");
        }
        git(root, &["commit", "-qm", "record staged opt-in"]);
        let recorded = Command::new("git")
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(["show", "HEAD:docket.toml"])
            .output()
            .unwrap();
        assert!(recorded.status.success(), "{recorded:?}");
        assert_eq!(recorded.stdout, opted_in.as_bytes());
    }

    #[test]
    fn flock_does_not_hide_destructive_commands() {
        let dir = tempfile::tempdir().unwrap();
        for (command, reason) in [
            ("flock /tmp/x git reset --hard", "git reset --hard"),
            ("flock -x -w 1 /tmp/x git clean -fd", "git clean with force"),
            (
                "flock /tmp/x -c 'git push origin main:main'",
                "main and master are protected",
            ),
            ("flock --timeout=1 /tmp/x rm unwanted", "use /usr/bin/rm"),
        ] {
            let out = shell(dir.path(), command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(reason), "{command}: {out:?}");
        }
        assert!(
            shell(dir.path(), "flock -s /tmp/x git status")
                .status
                .success()
        );
    }

    #[test]
    fn shell_launchers_check_inline_commands_without_running_them() {
        let dir = repo();
        for command in [
            "script -c 'git reset --hard' /dev/null",
            "script -qc 'git reset --hard' /dev/null",
            "script -qc'git reset --hard' /dev/null",
            "script --command='git reset --hard' /dev/null",
            "script --comm 'git reset --hard' /dev/null",
            "script /dev/null -c 'git reset --hard'",
            "script -c 'git status' -c 'git reset --hard' /dev/null",
            "script /dev/null -- git reset --hard",
            "su --session-command 'git reset --hard'",
            "runuser -c 'git reset --hard' root",
            "runuser -u root -g root -- git reset --hard",
            "sg users -c 'git reset --hard'",
            "newgrp --command='git reset --hard' users",
        ] {
            let out = shell(dir.path(), command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("git reset --hard"),
                "{command}: {out:?}"
            );
        }
        for command in [
            "script -qc 'printf %s \"git reset --hard\"' /dev/null",
            "script -O 'git reset --hard' -c 'git status'",
            "su -c 'git status'",
            "runuser -u root -- printf %s '-c' 'git reset --hard'",
        ] {
            let out = shell(dir.path(), command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn a_read_only_pipeline_can_precede_a_checked_git_write() {
        let dir = repo();
        let root = dir.path();
        put(root.join("readme.txt"), "text\n");
        put(root.join("fresh.py"), "# new\n");
        let out = shell(root, "git status --short | head -n 2 && git add readme.txt");
        assert!(out.status.success(), "{out:?}");
        let out = shell(root, "git status --short | head -n 2 && git add .");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("fresh.py"), "{out:?}");
    }

    #[test]
    fn merge_cannot_import_new_python_into_the_index_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        git(root, &["switch", "-c", "incoming-text"]);
        put(root.join("incoming.txt"), "# text only\n");
        git(root, &["add", "incoming.txt"]);
        git(root, &["commit", "-qm", "incoming text"]);
        git(root, &["switch", "-c", "incoming"]);
        put(root.join("fixture.py"), "# Python to merge\n");
        git(root, &["add", "fixture.py"]);
        git(root, &["commit", "-qm", "incoming Python"]);
        git(root, &["switch", "--detach", "incoming-text^"]);
        git(root, &["rm", "existing.py"]);
        put(root.join("ours.txt"), "# divergent commit\n");
        git(root, &["add", "ours.txt"]);
        git(root, &["commit", "-qm", "ours"]);
        for command in [
            "git merge --no-commit --no-ff incoming",
            "git merge --no-edit incoming",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("fixture.py"), "{out:?}");
        }
        let allowed = shell(root, "git merge --no-commit --no-ff incoming-text");
        assert!(allowed.status.success(), "{allowed:?}");
        git(root, &["merge", "--no-commit", "--no-ff", "incoming-text"]);
        assert!(shell(root, "git merge --continue").status.success());
        git(root, &["merge", "--abort"]);
        git(root, &["merge", "--no-commit", "--no-ff", "incoming"]);
        let out = docket(root).args(["check", "--json"]).output().unwrap();
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["fixture.py"],
            "{out:?}"
        );
        let out = shell(root, "git merge --continue");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("fixture.py"), "{out:?}");
        git(root, &["merge", "--abort"]);
    }

    #[test]
    fn cherry_pick_continue_checks_resolutions_and_remaining_picks() {
        let dir = repo();
        let root = dir.path();
        put(root.join("example.txt"), "base\n");
        git(root, &["add", "example.txt"]);
        git(root, &["commit", "-qm", "base text"]);
        git(root, &["switch", "-c", "incoming-text"]);
        put(root.join("example.txt"), "theirs\n");
        git(root, &["add", "example.txt"]);
        git(root, &["commit", "-qm", "theirs"]);
        git(root, &["switch", "-c", "incoming-python"]);
        put(root.join("later.py"), "# later pick\n");
        git(root, &["add", "later.py"]);
        git(root, &["commit", "-qm", "Python after the conflict"]);
        git(root, &["switch", "--detach", "incoming-text^"]);
        put(root.join("example.txt"), "ours\n");
        git(root, &["add", "example.txt"]);
        git(root, &["commit", "-qm", "ours"]);

        let conflict = git_output(root, &["cherry-pick", "incoming-text"]);
        assert!(
            !conflict.status.success() && root.join(".git/CHERRY_PICK_HEAD").is_file(),
            "{conflict:?}"
        );
        put(root.join("example.txt"), "resolved\n");
        git(root, &["add", "example.txt"]);
        put(root.join("extra.py"), "# not part of the pick\n");
        git(root, &["add", "extra.py"]);
        let denied = shell(root, "git cherry-pick --continue");
        assert_eq!(denied.status.code(), Some(2), "{denied:?}");
        assert!(stderr(&denied).contains("extra.py"), "{denied:?}");
        git(root, &["restore", "--staged", "--", "extra.py"]);
        let allowed = shell(root, "git cherry-pick --continue");
        assert!(allowed.status.success(), "{allowed:?}");
        git(
            root,
            &["-c", "core.editor=true", "cherry-pick", "--continue"],
        );

        git(root, &["switch", "--detach", "HEAD^"]);
        let conflict = git_output(root, &["cherry-pick", "incoming-text", "incoming-python"]);
        assert!(
            !conflict.status.success() && root.join(".git/sequencer/todo").is_file(),
            "{conflict:?}"
        );
        put(root.join("example.txt"), "resolved\n");
        git(root, &["add", "example.txt"]);
        let denied = shell(root, "git cherry-pick --continue");
        assert_eq!(denied.status.code(), Some(2), "{denied:?}");
        assert!(stderr(&denied).contains("later.py"), "{denied:?}");
        git(root, &["cherry-pick", "--abort"]);
    }

    #[test]
    fn restoring_a_stash_cannot_introduce_new_python_without_opt_in() {
        let dir = repo();
        let root = dir.path();
        put(root.join("existing.py"), "# stashed edit\n");
        git(root, &["add", "existing.py"]);
        git(root, &["stash", "push", "-m", "edit existing Python"]);
        put(root.join("new.py"), "# stashed addition\n");
        git(root, &["add", "new.py"]);
        git(root, &["stash", "push", "-m", "new Python"]);
        for command in [
            "git stash apply --index",
            "git stash pop --index 0",
            "git stash branch recovery",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("new.py"), "{out:?}");
        }
        for command in [
            "git stash list",
            "git stash show 'stash@{0}'",
            "git stash apply --index 'stash@{1}'",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["stash", "apply", "--index"]);
        let out = docket(root).args(["check", "--json"]).output().unwrap();
        let report: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["new.py"],
            "{out:?}"
        );
        git(root, &["restore", "--staged", "--", "new.py"]);
        fs::remove_file(root.join("new.py")).unwrap();
        put(root.join("untracked.py"), "# keep in stash\n");
        git(
            root,
            &[
                "stash",
                "push",
                "--include-untracked",
                "-m",
                "untracked Python",
            ],
        );
        let out = shell(root, "git stash apply");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("untracked.py"), "{out:?}");
    }

    #[test]
    fn pull_is_allowed_without_python_opt_in() {
        let source = repo();
        let checkout = tempfile::tempdir().unwrap();
        let root = checkout.path();
        git(root, &["clone", source.path().to_str().unwrap(), "."]);
        for command in ["git pull", "git pull --ff-only", "git pull --dry-run"] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["pull", "--ff-only"]);
        put(source.path().join("new.py"), "# from remote\n");
        git(source.path(), &["add", "new.py"]);
        git(source.path(), &["commit", "-qm", "remote Python"]);
        put(root.join("ours.txt"), "# local divergence\n");
        git(root, &["add", "ours.txt"]);
        git(root, &["commit", "-qm", "ours"]);
        let out = shell(root, "git pull --no-rebase --no-ff --no-edit");
        assert!(out.status.success(), "{out:?}");
        git(root, &["pull", "--no-rebase", "--no-ff", "--no-edit"]);
        git(root, &["cat-file", "-e", "HEAD:new.py"]);
        git(root, &["rev-parse", "--verify", "HEAD^2"]);
    }

    #[test]
    fn interactive_commit_checks_paths_not_yet_in_the_index() {
        let dir = repo();
        let root = dir.path();
        put(root.join("new.py"), "# untracked before the menu opens\n");
        put(root.join("readme.txt"), "text to commit\n");
        git(root, &["add", "readme.txt"]);
        for command in ["git commit --interactive", "git commit --interact"] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("new.py"), "{out:?}");
        }
        let allowed = shell(root, "git commit -m 'only staged text'");
        assert!(allowed.status.success(), "{allowed:?}");
        git(root, &["commit", "-qm", "only staged text"]);
        assert!(
            !git_output(root, &["cat-file", "-e", "HEAD:new.py"])
                .status
                .success()
        );
        assert!(root.join("new.py").is_file());
        fs::remove_file(root.join("new.py")).unwrap();
        let allowed = shell(root, "git commit --interactive");
        assert!(allowed.status.success(), "{allowed:?}");
    }

    #[test]
    fn quoted_computed_commit_messages_do_not_change_the_path_selection() {
        let dir = repo();
        let root = dir.path();
        put(root.join("note.txt"), "# text\n");
        git(root, &["add", "note.txt"]);
        put(root.join("unrelated.py"), "# new Python\n");
        for command in [
            "git commit -m 'sample message'",
            "git commit -m \"$(printf 'sample message')\"",
            "git commit -m\"$(printf 'sample message')\"",
            "git commit --message=\"$(printf 'sample message')\"",
            "git commit -m \"$MESSAGE\"",
            "git commit -m \"$(git log -1 --format=%s)\"",
            "git commit -m \"$(printf '%s' --interactive)\"",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        for command in [
            "git commit -m $(printf 'sample --interactive')",
            "git commit -m \"$(printf sample)\"*",
            "git commit -m \"$@\"",
            "git commit -m \"${messages[@]}\"",
            "git commit \"$(printf '%s' --interactive)\"",
            "git commit -m sample -- \"$(printf unrelated.py)\"",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains("unrelated.py"), "{command}: {out:?}");
        }
        git(root, &["add", "unrelated.py"]);
        let out = shell(root, "git commit -m \"$(printf 'sample message')\"");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("unrelated.py"), "{out:?}");
    }

    #[test]
    fn configured_git_aliases_receive_the_underlying_command_checks() {
        let dir = repo();
        let root = dir.path();
        git(root, &["config", "alias.aa", "add -A ."]);
        git(root, &["config", "alias.ci", "commit -v"]);
        git(
            root,
            &["config", "alias.add-text", "add 'notes and #text.txt'"],
        );
        git(root, &["config", "alias.st", "status --short"]);
        git(root, &["config", "alias.see", "st"]);
        git(root, &["config", "alias.grep", "reset --hard"]);
        git(root, &["config", "alias.erase", "reset --hard"]);
        git(root, &["config", "alias.shell-add", "!git add -A"]);
        put(root.join("notes and #text.txt"), "# text\n");
        put(root.join("fresh.py"), "# new Python\n");
        for (command, reason) in [
            ("git aa", "fresh.py"),
            ("git -c alias.stage-all='add -A .' stage-all", "fresh.py"),
            ("git erase", "git reset --hard"),
            ("git shell-add", "shell alias"),
            (
                "git config alias.later 'add -A .' && git later",
                "change Git aliases",
            ),
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(stderr(&out).contains(reason), "{command}: {out:?}");
        }
        for command in [
            "git st",
            "git see",
            "git grep text",
            "git add-text",
            "git see && git add-text",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        git(root, &["aa"]);
        let denied = shell(root, "git ci -m sample");
        assert_eq!(denied.status.code(), Some(2), "{denied:?}");
        assert!(stderr(&denied).contains("fresh.py"), "{denied:?}");
        let allowed = shell(root, "git ci -m 'text only' -- 'notes and #text.txt'");
        assert!(allowed.status.success(), "{allowed:?}");
    }

    #[test]
    fn whole_tree_pathspecs_are_blocked_only_for_worktree_restores() {
        let dir = repo();
        let root = dir.path();
        put(root.join("top.txt"), "top\n");
        fs::create_dir(root.join("nested")).unwrap();
        put(root.join("nested/bottom.txt"), "bottom\n");
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "tracked files"]);
        for spec in ["*", "./*", ":(top)*", ":(top,glob)**/*", ":/*", ":"] {
            let listing = git_output(root, &["ls-files", "--", spec]);
            let paths = String::from_utf8(listing.stdout).unwrap();
            assert!(
                listing.status.success()
                    && paths.contains("top.txt")
                    && paths.contains("nested/bottom.txt"),
                "{spec}: {paths}"
            );
            for command in [
                format!("git restore -- '{spec}'"),
                format!("git checkout -- '{spec}'"),
            ] {
                let out = shell(root, &command);
                assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
                assert!(
                    stderr(&out).contains("broad git checkout/restore"),
                    "{command}: {out:?}"
                );
            }
            let out = shell(root, &format!("git restore --staged -- '{spec}'"));
            assert!(out.status.success(), "{spec}: {out:?}");
        }
        for command in [
            "git restore -- 'nested/*.txt'",
            "git restore -- ':(literal)*'",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
    }

    #[test]
    fn output_to_dev_null_does_not_prevent_checked_git_writes() {
        let dir = repo();
        let root = dir.path();
        put(root.join("note.txt"), "# text\n");
        put(root.join("new.py"), "# new Python\n");
        for command in [
            "git add note.txt 2>/dev/null",
            "git add note.txt >'/dev/null' 2>&1",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        let out = shell(root, "git add new.py 2>/dev/null");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("new.py"), "{out:?}");
        for target in ["docket.toml", ".git/index", "\"$OUTPUT\""] {
            let command = format!("git add note.txt 2>{target}");
            let out = shell(root, &command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("run Git writes separately"),
                "{command}: {out:?}"
            );
        }
    }

    #[test]
    fn broad_index_only_restore_does_not_discard_worktree_edits() {
        let dir = repo();
        let root = dir.path();
        put(root.join("README.md"), "readme before\n");
        git(root, &["add", "README.md"]);
        git(root, &["commit", "-qm", "readme"]);
        put(root.join("README.md"), "readme edited\n");
        git(root, &["add", "README.md"]);
        for command in [
            "git restore --staged .",
            "git restore -S -- .",
            "git restore --sta --no-worktree .",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        for command in [
            "git restore .",
            "git restore --staged --worktree .",
            "git restore -SW .",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("broad git checkout/restore"),
                "{out:?}"
            );
        }
        git(root, &["restore", "--staged", "."]);
        let staged = git_output(root, &["diff", "--cached", "--name-only"]);
        assert!(
            staged.status.success() && staged.stdout.is_empty(),
            "{staged:?}"
        );
        assert_eq!(
            fs::read_to_string(root.join("README.md")).unwrap(),
            "readme edited\n"
        );
    }

    fn git_output(root: &Path, args: &[&str]) -> Output {
        Command::new("git")
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap()
    }

    fn git(root: &Path, args: &[&str]) {
        let out = git_output(root, args);
        assert!(out.status.success(), "{out:?}");
    }

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q"]);
        fs::create_dir(dir.path().join("tickets")).unwrap();
        put(dir.path().join("docket.toml"), "prefix = 'app'\n");
        put(dir.path().join("existing.py"), "# preexisting\n");
        git(dir.path(), &["add", "docket.toml", "existing.py"]);
        git(dir.path(), &["commit", "-qm", "seed"]);
        dir
    }

    #[test]
    fn check_rejects_staged_python_but_allows_changes_to_existing_python() {
        let dir = repo();
        let root = dir.path();
        put(root.join("existing.py"), "# edited\n");
        put(root.join("new.py"), "# new\n");
        git(root, &["add", "existing.py", "new.py"]);
        let check = || docket(root).args(["check", "--json"]).output().unwrap();
        let out = check();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let reply: Report = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            reply
                .errors
                .into_iter()
                .map(|finding| finding.file)
                .collect::<Vec<_>>(),
            ["new.py"],
            "{out:?}"
        );
        git(root, &["restore", "--staged", "new.py"]);
        assert!(check().status.success());
        let all = docket(root)
            .args(["check", "--all", "--json"])
            .output()
            .unwrap();
        assert_eq!(all.status.code(), Some(2), "{all:?}");
        fs::remove_file(root.join("new.py")).unwrap();
        assert!(
            docket(root)
                .args(["check", "--all"])
                .output()
                .unwrap()
                .status
                .success()
        );
    }

    #[test]
    fn python_hook_checks_the_destination_and_git_selection() {
        let dir = repo();
        let root = dir.path();
        fs::create_dir(root.join("scripts")).unwrap();
        put(root.join("scripts/new file.py"), "# new\n");
        put(root.join("ignored.py"), "# ignored\n");
        put(root.join(".gitignore"), "ignored.py\n");
        put(root.join("ok.rs"), "// fine\n");
        for command in [
            "git add .",
            "git add -A",
            "git add -N scripts",
            "touch not-yet.py && git add not-yet.py",
            "git add -f ignored.py",
            "git add -- 'scripts/*.py'",
            "git -C scripts add .",
            "cd scripts && git add .",
            "cd missing; git add .",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
            assert!(
                stderr(&out).contains("allow_python = true"),
                "{command}: {out:?}"
            );
        }
        for command in [
            "git add existing.py ok.rs",
            "git add -u",
            "git add --dry-run .",
            "git commit -m message",
        ] {
            let out = shell(root, command);
            assert!(out.status.success(), "{command}: {out:?}");
        }
        for (path, code) in [
            ("missing/dir/new.py", 2),
            ("scripts/new file.py", 2),
            ("existing.py", 0),
            ("new.rs", 0),
        ] {
            let out = write_hook(root, path);
            assert_eq!(out.status.code(), Some(code), "{path}: {out:?}");
        }
        git(root, &["add", "-N", "scripts"]);
        for command in [
            "git commit -m message",
            "git commit -am message",
            "git add scripts",
        ] {
            let out = shell(root, command);
            assert_eq!(out.status.code(), Some(2), "{command}: {out:?}");
        }
        git(root, &["add", "scripts"]);
        let out = shell(root, "git commit -m message");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
    }

    #[test]
    fn a_batch_cannot_stage_python_under_a_policy_the_commit_will_not_include() {
        let dir = repo();
        let root = dir.path();
        put(root.join("fresh.py"), "# new\n");
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        let add_and_commit = "git add fresh.py && git commit -m sample";
        let out = shell(root, add_and_commit);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(
            stderr(&out).contains("run Git writes separately"),
            "{out:?}"
        );
        assert!(shell(root, "git add fresh.py").status.success());
        git(root, &["add", "fresh.py"]);
        let out = shell(root, "git commit -m sample");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("fresh.py"), "{out:?}");
        git(root, &["restore", "--staged", "--", "fresh.py"]);
        git(root, &["add", "docket.toml"]);
        let out = shell(root, "git add fresh.py && git commit -m sample -- fresh.py");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(
            stderr(&out).contains("run Git writes separately"),
            "{out:?}"
        );
        assert!(shell(root, add_and_commit).status.success());
        let out = shell(
            root,
            "printf \"prefix = 'app'\\n\" > docket.toml && git add . && git commit -m sample",
        );
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("docket.toml"), "{out:?}");
        git(root, &["add", "fresh.py"]);
        put(
            root.join("docket.toml"),
            "prefix = 'app'\n# opt-in removed\n",
        );
        let out = shell(root, "git add docket.toml && git commit -m sample");
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(stderr(&out).contains("docket.toml"), "{out:?}");
    }

    #[test]
    fn repo_opt_in_allows_python_in_hooks_and_check() {
        let dir = repo();
        let root = dir.path();
        put(
            root.join("docket.toml"),
            "prefix = 'app'\nallow_python = true\n",
        );
        assert!(write_hook(root, "new.py").status.success());
        put(root.join("new.py"), "# new\n");
        git(root, &["add", "docket.toml"]);
        assert!(
            shell(root, "touch new.py && git add . && git commit -m python")
                .status
                .success()
        );
        git(root, &["add", "new.py"]);
        assert!(shell(root, "git commit -m message").status.success());
        let out = docket(root).args(["check", "--all"]).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(shell(root, "git clean -f").status.code(), Some(2));
    }
}
