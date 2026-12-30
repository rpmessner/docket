mod executable;
mod support;
#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::{fs, io::Write, os::unix::fs::symlink, path::Path, process::Command};

    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Decision {
        version: u8,
        pull: String,
        head: Option<String>,
        approved: bool,
        approved_at: Option<String>,
        reason: String,
    }

    const URL: &str = "https://github.com/demo/app/pull/42";
    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn put(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        fs::File::create(path)
            .expect("fixture")
            .write_all(text.as_bytes())
            .expect("write");
    }

    fn git(root: &Path, args: &[&str]) {
        let result = Command::new("git")
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .output()
            .expect("git");
        assert!(result.status.success(), "{result:?}");
    }

    fn checkout(root: &Path) {
        git(root, &["init", "-q"]);
        git(
            root,
            &["remote", "add", "origin", "git@github.com:demo/app.git"],
        );
    }

    /// Cache `origin/main` as the default branch, as a clone does.
    fn cache_origin(root: &Path) {
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "--allow-empty",
                "-qm",
                "seed",
            ],
        );
        git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
    }

    fn setup(mode: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        checkout(root);
        cache_origin(root);
        put(
            &root.join("docket/config.toml"),
            &format!("{mode} = [{root:?}]"),
        );
        crate::executable::install(
            &root.join("gh"),
            &format!(
                "#!/bin/sh\n[ \"$*\" = 'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName' ] || exit 1\necho '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"feat/demo-1-work\",\"baseRefName\":\"main\"}}'\n"
            ),
            0o755,
        );
        dir
    }

    fn docket(root: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docket"));
        command
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env_remove("DOCKET_CONFIG_DIR")
            .env_remove("FOREMAN_CONFIG_DIR")
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()));
        command
    }

    fn show_output(root: &Path) -> std::process::Output {
        docket(root)
            .args(["pull", "show", URL, "--json"])
            .output()
            .expect("show")
    }

    fn show(root: &Path, success: bool) -> Decision {
        let output = show_output(root);
        assert_eq!(output.status.success(), success, "{output:?}");
        // The merge hook checks the exact key set, including null heads.
        let fields: std::collections::BTreeMap<String, Option<serde::de::IgnoredAny>> =
            serde_json::from_slice(&output.stdout).expect("object");
        assert_eq!(
            fields.keys().collect::<Vec<_>>(),
            [
                "approved",
                "approved_at",
                "head",
                "pull",
                "reason",
                "version"
            ]
        );
        serde_json::from_slice(&output.stdout).expect("json")
    }

    const FACTORY: &str = "\
x-house:
  merge-types:
    protectedPaths: [agents/claude-hooks/, pi/house-guard/, factory/, .factory/]
    types:
      production: {owner_approve: true, review: true, gate: full}
      personal: {owner_approve: false, review: true, gate: full}
      prototyping: {owner_approve: false, review: false, gate: builds-and-tests}
";

    fn project_type(root: &Path, kind: &str) {
        put(
            &root.join("docket/projects.toml"),
            &format!("[[repos]]\nkey = 'app'\npath = {root:?}\n type = '{kind}'\n"),
        );
    }

    fn typed_setup(kind: &str) -> tempfile::TempDir {
        let dir = setup("repos");
        let root = dir.path();
        let skills = root.join("skills");
        fs::create_dir(&skills).unwrap();
        checkout(&skills);
        git(
            &skills,
            &[
                "remote",
                "set-url",
                "origin",
                "git@github.com:rpmessner/skills.git",
            ],
        );
        put(&skills.join("factory/factory.yaml"), FACTORY);
        git(&skills, &["add", "factory/factory.yaml"]);
        cache_origin(&skills);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}, {skills:?}]"),
        );
        put(&root.join("docket.toml"), "prefix = 'demo'\n");
        project_type(root, kind);
        crate::executable::install(
            &root.join("gh"),
            &format!(
                concat!(
                    "#!/bin/sh\ncase \"$*\" in\n",
                    "  'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName') cat production.json ;;\n",
                    "  'pr view {URL} --json '*) cat live.json ;;\n",
                    "  'api repos/demo/app/pulls/42/files?per_page=100&page=1 '*) cat files.json ;;\n",
                    "  *) exit 1 ;;\nesac\n"
                ),
                URL = URL
            ),
            0o755,
        );
        typed_pull(root, HEAD, "## Merge Danger\n\n**Door:** two-way");
        put(&root.join("files.json"), r#"[{"filename":"src/app.rs"}]"#);
        dir
    }

    fn typed_pull(root: &Path, head: &str, body: &str) {
        let fields = format!(
            r#""url":"{URL}","state":"OPEN","headRefOid":"{head}","headRefName":"feat/demo-1-work","baseRefName":"main""#
        );
        put(&root.join("production.json"), &format!("{{{fields}}}"));
        let body = serde_json::to_string(body).unwrap();
        put(
            &root.join("live.json"),
            &format!(
                r#"{{{fields},"baseRefOid":"cccccccccccccccccccccccccccccccccccccccc","body":{body},"changedFiles":1}}"#
            ),
        );
    }

    fn stage(from: &str, to: &str, head: &str) -> String {
        format!(
            "- Stage log: {{\"kind\":\"stage\",\"from\":\"{from}\",\"to\":\"{to}\",\"head\":\"{head}\",\"graph\":\"allowed\"}}\n"
        )
    }

    fn loop_text(root: &Path, stages: &str) {
        put(
            &root.join("builds/demo-1/loop.md"),
            &format!("# Build loop\n\n- Tickets: demo-1\n- Branch: feat/demo-1-work\n{stages}"),
        );
    }

    const GATE_PATH: &str = "builds/demo-1/gate-results.json";
    const RECORDS_REF: &str = "refs/remotes/origin/chore/demo-1-records";

    fn record_gate(root: &Path, head: &str, result: &str) -> std::process::Output {
        docket(root)
            .args([
                "pull",
                "record-gate",
                URL,
                head,
                result,
                "cargo test --locked",
                "touch must-not-run",
            ])
            .output()
            .expect("record gate")
    }

    fn write_gate(root: &Path, head: &str, result: &str) {
        let output = record_gate(root, head, result);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            serde_json::from_slice::<String>(&output.stdout).unwrap(),
            GATE_PATH
        );
        assert!(!root.join("must-not-run").exists());
    }

    fn commit_gate(root: &Path) {
        git(root, &["add", GATE_PATH]);
        git_out(root, &["commit", "-qm", "record gate", "--", GATE_PATH]);
    }

    #[test]
    fn committed_gate_record_allows_prototyping_without_a_loop_log() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        refused(root, true, "missing");
        write_gate(root, HEAD, "pass");
        refused(root, true, "missing");
        commit_gate(root);
        let verdict = show(root, true);
        assert_eq!(verdict.reason, "type_prototyping");
        assert_eq!(verdict.head.as_deref(), Some(HEAD));
        assert_eq!(verdict.approved_at, None);

        let reader = typed_setup("prototyping");
        let reader = reader.path();
        let remote = root.to_str().unwrap();
        let spec = format!("HEAD:{RECORDS_REF}");
        git(reader, &["fetch", "-q", remote, &spec]);
        assert!(!reader.join(GATE_PATH).exists());
        assert_eq!(show(reader, true), verdict);
    }

    #[test]
    fn gate_record_refuses_a_stale_pin_and_never_approves_an_unrelated_head() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        assert!(!record_gate(root, OLD, "pass").status.success());
        assert!(!root.join(GATE_PATH).exists());
        write_gate(root, HEAD, "pass");
        commit_gate(root);
        typed_pull(root, OLD, "");
        refused(root, true, "missing");
        write_gate(root, OLD, "fail");
        commit_gate(root);
        typed_pull(root, HEAD, "");
        assert_eq!(show(root, true).reason, "type_prototyping");
    }

    #[test]
    fn gate_record_failure_and_unreadable_record_do_not_fall_back_to_a_pass() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        loop_text(root, &check("gate", HEAD, "pass", "publish"));
        assert_eq!(show(root, true).reason, "type_prototyping");
        write_gate(root, HEAD, "fail");
        commit_gate(root);
        refused(root, true, "missing");
        put(&root.join(GATE_PATH), "not a gate record");
        commit_gate(root);
        refused(root, true, "missing");
    }

    #[test]
    fn gate_record_keeps_review_and_owner_approval_requirements() {
        let dir = typed_setup("personal");
        let root = dir.path();
        write_gate(root, HEAD, "pass");
        commit_gate(root);
        refused(root, true, "missing");
        loop_text(root, &check("review", HEAD, "pass", "publish"));
        assert_eq!(show(root, true).reason, "type_personal");
        project_type(root, "production");
        refused(root, true, "missing");
    }

    #[test]
    fn gate_record_carries_only_across_clean_merges_that_keep_the_tested_tree() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        git(root, &["branch", "-M", "main"]);
        git(root, &["checkout", "-qb", "feat/demo-1-work"]);
        put(&root.join("app.rs"), "pull work\n");
        git(root, &["add", "app.rs"]);
        git_out(root, &["commit", "-qm", "pull work"]);
        let tested = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &tested, "");

        git(root, &["checkout", "-qb", "chore/demo-1-records", "main"]);
        write_gate(root, &tested, "pass");
        commit_gate(root);
        git(root, &["update-ref", RECORDS_REF, "HEAD"]);
        git(root, &["checkout", "-q", "main"]);
        git_out(
            root,
            &["commit", "--allow-empty", "-qm", "base moves, tree stays"],
        );
        git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git(root, &["checkout", "-q", "feat/demo-1-work"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let carried = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &carried, "");
        assert_eq!(show(root, true).reason, "type_prototyping");
        loop_text(root, &check("gate", &carried, "fail", "publish"));
        refused(root, true, "missing");
        fs::remove_file(root.join("builds/demo-1/loop.md")).unwrap();

        git(root, &["checkout", "-q", "main"]);
        put(&root.join("base.rs"), "new base content\n");
        git(root, &["add", "base.rs"]);
        git_out(root, &["commit", "-qm", "base moves and tree changes"]);
        git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git(root, &["checkout", "-q", "feat/demo-1-work"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let changed = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &changed, "");
        refused(root, true, "missing");
    }

    fn routing(root: &Path) -> String {
        let output = docket(root)
            .args(["repo", "review-routing", "--json"])
            .output()
            .expect("review routing");
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        String::from_utf8(output.stdout).expect("routing JSON")
    }

    #[test]
    fn review_routing_works_before_a_pull_or_ticket_exists() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        for path in ["docket.toml", "live.json", "production.json", "files.json"] {
            fs::remove_file(root.join(path)).unwrap();
        }
        crate::executable::install(
            &root.join("gh"),
            "#!/bin/sh\ntouch gh-called\nexit 1\n",
            0o755,
        );
        for (kind, needs_review) in [
            ("prototyping", false),
            ("personal", true),
            ("production", true),
        ] {
            project_type(root, kind);
            assert_eq!(
                routing(root),
                format!("{{\"project_type\":\"{kind}\",\"needs_review\":{needs_review}}}\n")
            );
        }
        assert!(!root.join("gh-called").exists());
    }

    #[derive(serde::Deserialize)]
    struct Rules {
        project_type: Option<String>,
        answer: Option<RulesAnswer>,
    }

    #[derive(serde::Deserialize)]
    struct RulesAnswer {
        stages: Vec<RulesStage>,
        approval: RulesApproval,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RulesStage {
        stage: String,
        applies: bool,
        why: RulesWhy,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RulesWhy {
        setting: String,
        value: String,
        risks: Vec<serde::de::IgnoredAny>,
        #[serde(rename = "ticket_exception")]
        _ticket_exception: Option<serde::de::IgnoredAny>,
    }

    #[derive(serde::Deserialize)]
    struct RulesApproval {
        owner_needed: bool,
    }

    fn rules(root: &Path) -> Rules {
        read_rules(root, &[])
    }

    fn read_rules(root: &Path, options: &[&str]) -> Rules {
        let ticket_file = root.join("tickets/demo-1.md");
        if !ticket_file.exists() {
            fs::create_dir_all(root.join("tickets")).unwrap();
            put(&ticket_file, &ticket("demo-1", "open", ""));
        }
        let output = docket(root)
            .args(["repo", "rules", "demo-1", "--json"])
            .args(options)
            .output()
            .expect("rules");
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice(&output.stdout).expect("rules JSON")
    }

    #[test]
    fn repo_rules_agrees_with_review_routing_for_each_type() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        for kind in ["prototyping", "personal", "production"] {
            project_type(root, kind);
            let found = rules(root);
            let answer = found.answer.expect("an answer");
            assert_eq!(found.project_type.as_deref(), Some(kind));
            // The ticket's Visual change is unanswered, which routes as a visual change:
            // review applies to it under every type.
            let review = answer.stages.iter().find(|s| s.stage == "review").unwrap();
            assert!(review.applies);
            assert_eq!(
                routing(root),
                format!(
                    "{{\"project_type\":\"{kind}\",\"needs_review\":{}}}\n",
                    kind != "prototyping"
                )
            );
            assert_eq!(answer.approval.owner_needed, kind == "production");
        }
    }

    #[test]
    fn repo_rules_reports_the_factory_install_rule_until_settings_activation() {
        let dir = typed_setup("production");
        let root = dir.path();
        fs::create_dir_all(root.join("tickets")).unwrap();
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        for args in [
            &["settings", "change", "install=never", "--owner"][..],
            &["settings", "preview", "--owner"],
            &["settings", "save", "--owner"],
        ] {
            let output = docket(root).args(args).output().unwrap();
            assert!(output.status.success(), "{args:?}: {output:?}");
        }
        for kind in ["production", "personal", "prototyping"] {
            project_type(root, kind);
            let answer = rules(root).answer.unwrap();
            let install = answer.stages.iter().find(|s| s.stage == "install").unwrap();
            assert!(install.applies, "{kind}");
            assert_eq!(install.why.setting, "install", "{kind}");
            assert_eq!(install.why.value, "always", "{kind}");
            assert!(install.why.risks.is_empty(), "{kind}");
        }
    }

    #[test]
    fn repo_rules_has_no_answer_when_the_type_cannot_be_read() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        put(&root.join("docket/projects.toml"), "[[repos]");
        let found = rules(root);
        assert_eq!(found.project_type, None);
        assert!(found.answer.is_none());
    }

    #[test]
    fn review_routing_uses_production_for_a_registered_project_without_a_type() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        put(
            &root.join("docket/projects.toml"),
            &format!("[[repos]]\nkey = 'app'\npath = {root:?}\n"),
        );
        assert_eq!(
            routing(root),
            "{\"project_type\":\"production\",\"needs_review\":true}\n"
        );
        loop_text(root, &check("gate", HEAD, "pass", "publish"));
        refused(root, true, "missing");
    }

    #[test]
    fn review_routing_does_not_default_unresolved_owner_settings() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        let settings = root.join("docket/projects.toml");
        let unknown = "{\"project_type\":null,\"needs_review\":null}\n";
        loop_text(root, &check("gate", HEAD, "pass", "publish"));
        for text in [
            format!("[[repos]]\nkey = 'app'\npath = {root:?}\ntype = 'unknown'\n"),
            format!("[[repos]]\nkey = 'app'\npath = {root:?}\ntype = false\n"),
            format!(
                "[[repos]]\nkey = 'app'\npath = {root:?}\ntype = 'prototyping'\n[[repos]]\nkey = 'other'\npath = {root:?}\ntype = 'personal'\n"
            ),
            "[[repos]".to_owned(),
        ] {
            put(&settings, &text);
            assert_eq!(routing(root), unknown, "{text}");
            refused(root, true, "missing");
        }
        fs::remove_file(settings).unwrap();
        assert_eq!(routing(root), unknown);
        refused(root, true, "missing");
    }

    #[test]
    fn review_routing_and_verdict_follow_the_same_cached_factory_rule() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        let skills = root.join("skills");
        put(
            &skills.join("factory/factory.yaml"),
            &FACTORY.replace("review: false", "review: true"),
        );
        loop_text(root, &check("gate", HEAD, "pass", "publish"));
        assert_eq!(
            routing(root),
            "{\"project_type\":\"prototyping\",\"needs_review\":false}\n"
        );
        assert_eq!(show(root, true).reason, "type_prototyping");

        git(&skills, &["add", "factory/factory.yaml"]);
        cache_origin(&skills);
        assert_eq!(
            routing(root),
            "{\"project_type\":\"prototyping\",\"needs_review\":true}\n"
        );
        refused(root, true, "missing");

        git(&skills, &["update-ref", "-d", "refs/remotes/origin/main"]);
        assert_eq!(
            routing(root),
            "{\"project_type\":\"prototyping\",\"needs_review\":null}\n"
        );
        refused(root, true, "missing");
    }

    #[test]
    fn personal_pull_with_gate_and_review_at_head_is_approved() {
        let dir = typed_setup("personal");
        let root = dir.path();
        assert_eq!(show(root, true).reason, "missing");
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        let decision = show(root, true);
        assert_eq!(decision.reason, "type_personal");
        assert!(decision.approved);
        assert_eq!(decision.head.as_deref(), Some(HEAD));
        assert!(decision.approved_at.is_none());
        typed_pull(root, OLD, "");
        refused(root, true, "missing");
    }

    fn check(kind: &str, head: &str, result: &str, stage: &str) -> String {
        format!(
            "- Stage log: {{\"at\":\"2026-12-19T12:00:00Z\",\"kind\":\"check\",\"check\":\"{kind}\",\"head\":\"{head}\",\"result\":\"{result}\",\"stage\":\"{stage}\",\"foreman\":\"t1\",\"evidence\":\"builds/demo-1/pr.md\"}}\n"
        )
    }

    fn carried_gate_check(head: &str, tested: &str) -> String {
        check("gate", head, "pass", "publish").replace(
            "/pr.md\"}",
            &format!("/gates.json\",\"tested\":\"{tested}\"}}"),
        )
    }

    #[test]
    fn carried_gate_accepts_a_tree_equal_base_merge_and_publish_documents() {
        let dir = typed_setup("personal");
        let root = dir.path();
        git(root, &["branch", "-M", "main"]);
        git(root, &["checkout", "-qb", "feat/demo-1-work"]);
        put(&root.join("app.rs"), "pull work\n");
        git(root, &["add", "app.rs"]);
        git_out(root, &["commit", "-qm", "pull work"]);
        let tested = git_out(root, &["rev-parse", "HEAD"]);
        git(root, &["checkout", "-q", "main"]);
        git_out(
            root,
            &[
                "commit",
                "--allow-empty",
                "-qm",
                "base moves without changing the tree",
            ],
        );
        git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git(root, &["checkout", "-q", "feat/demo-1-work"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        put(&root.join("builds/demo-1/pr.md"), "published body\n");
        git(root, &["add", "builds/demo-1/pr.md"]);
        git_out(
            root,
            &["commit", "-qm", "docs(demo-1): publish change documents"],
        );
        let head = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &head, "");
        loop_text(
            root,
            &(carried_gate_check(&head, &tested) + &check("review", &head, "pass", "publish")),
        );
        assert_eq!(show(root, true).reason, "type_personal");

        loop_text(
            root,
            &(carried_gate_check(&head, OLD) + &check("review", &head, "pass", "publish")),
        );
        refused(root, true, "missing");

        git_out(
            root,
            &["commit", "--allow-empty", "-qm", "not a base merge"],
        );
        let advanced = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &advanced, "");
        loop_text(
            root,
            &(carried_gate_check(&advanced, &head)
                + &check("review", &advanced, "pass", "publish")),
        );
        refused(root, true, "missing");
    }

    #[test]
    fn carried_gate_publish_documents_leave_out_the_gates_record() {
        let dir = typed_setup("personal");
        let root = dir.path();
        let tested = git_out(root, &["rev-parse", "HEAD"]);
        put(&root.join("builds/demo-1/pr.md"), "published body\n");
        put(&root.join("builds/demo-1/gates.json"), "{}\n");
        git(
            root,
            &["add", "builds/demo-1/pr.md", "builds/demo-1/gates.json"],
        );
        git_out(
            root,
            &["commit", "-qm", "docs(demo-1): publish change documents"],
        );
        let head = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &head, "");
        loop_text(
            root,
            &(carried_gate_check(&head, &tested) + &check("review", &head, "pass", "publish")),
        );
        refused(root, true, "missing");
    }

    #[test]
    fn carried_gate_refuses_a_clean_base_merge_that_changes_the_tested_tree() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        git(root, &["branch", "-M", "main"]);
        let tested = git_out(root, &["rev-parse", "HEAD"]);
        git(root, &["branch", "feat/demo-1-work"]);
        put(&root.join("app.rs"), "base change\n");
        git(root, &["add", "app.rs"]);
        git_out(root, &["commit", "-qm", "base change"]);
        git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git(root, &["checkout", "-q", "feat/demo-1-work"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let head = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &head, "");
        loop_text(root, &carried_gate_check(&head, &tested));
        refused(root, true, "missing");
    }

    #[test]
    fn carried_gate_refuses_code_in_a_publish_documents_commit() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        let tested = git_out(root, &["rev-parse", "HEAD"]);
        put(&root.join("app.rs"), "untested change\n");
        git(root, &["add", "app.rs"]);
        git_out(
            root,
            &["commit", "-qm", "docs(demo-1): publish change documents"],
        );
        let head = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &head, "");
        loop_text(root, &carried_gate_check(&head, &tested));
        refused(root, true, "missing");
    }

    #[test]
    fn personal_pull_uses_head_checks_after_try_it_and_a_gate_rerun() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", OLD)
                + &stage("review", "correct", OLD)
                + &stage("correct", "review", HEAD)
                + &stage("review", "try-it", HEAD)
                + &stage("try-it", "publish", HEAD)
                + &check("review", HEAD, "pass", "try-it")
                + &check("gate", HEAD, "pass", "publish")),
        );
        assert_eq!(show(root, true).reason, "type_personal");
    }

    #[test]
    fn latest_gate_failure_at_the_live_head_overrides_a_legacy_pass() {
        let dir = typed_setup("personal");
        let root = dir.path();
        let mut log = stage("build", "review", HEAD)
            + &check("review", HEAD, "pass", "publish")
            + &check("gate", HEAD, "pass", "publish")
            + &check("gate", HEAD, "fail", "publish")
            + &check("gate", OLD, "pass", "publish");
        loop_text(root, &log);
        refused(root, true, "missing");
        log.push_str(&check("gate", HEAD, "pass", "publish"));
        loop_text(root, &log);
        assert_eq!(show(root, true).reason, "type_personal");
    }

    #[test]
    fn latest_review_findings_or_send_back_at_the_live_head_override_a_pass() {
        let dir = typed_setup("personal");
        let root = dir.path();
        let passed = stage("build", "review", HEAD)
            + &stage("review", "publish", HEAD)
            + &check("review", HEAD, "pass", "review");
        for result in ["findings", "sent-back"] {
            loop_text(
                root,
                &(passed.clone() + &check("review", HEAD, result, "correct")),
            );
            refused(root, true, "missing");
        }
    }

    #[test]
    fn prototyping_uses_a_gate_check_without_review_and_ignores_other_heads() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        loop_text(root, &check("gate", OLD, "pass", "publish"));
        refused(root, true, "missing");
        loop_text(
            root,
            &(check("gate", HEAD, "pass", "publish") + &check("gate", OLD, "fail", "publish")),
        );
        assert_eq!(show(root, true).reason, "type_prototyping");
    }

    #[test]
    fn build_to_publish_needs_a_passing_current_gate_and_a_prototyping_rule() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        let publish = stage("build", "publish", HEAD);
        loop_text(root, &publish);
        refused(root, true, "missing");

        let passed = publish + &check("gate", HEAD, "pass", "publish");
        loop_text(root, &passed);
        let decision = show(root, true);
        assert_eq!(decision.reason, "type_prototyping");
        assert!(decision.approved);
        assert_eq!(decision.head.as_deref(), Some(HEAD));

        loop_text(
            root,
            &(passed.clone() + &check("gate", HEAD, "fail", "publish")),
        );
        refused(root, true, "missing");

        project_type(root, "personal");
        loop_text(root, &passed);
        refused(root, true, "missing");
    }

    #[test]
    fn personal_does_not_use_a_review_check_from_another_head() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &check("review", OLD, "pass", "try-it")),
        );
        refused(root, true, "missing");
    }

    #[test]
    fn linked_typed_pull_requires_fresh_base_without_an_owner_receipt() {
        let dir = typed_setup("personal");
        let root = dir.path();
        let code = root.join("code");
        fs::create_dir(&code).unwrap();
        checkout(&code);
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\ncode_repo = './code'\nwork_branch = 'main'\n",
        );
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        git(root, &["add", "docket.toml", "tickets"]);
        git_out(root, &["commit", "-qm", "link code"]);
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        let live = fs::read_to_string(root.join("live.json")).unwrap();
        put(
            &root.join("live.json"),
            &live.replace(
                "\"changedFiles\":1",
                r#""changedFiles":1,"statusCheckRollup":[{"state":"SUCCESS"}]"#,
            ),
        );
        crate::executable::install(
            &root.join("gh"),
            &format!(
                "#!/bin/sh\ncase \"$*\" in\n pr\\ view\\ *) cat live.json ;;\n api\\ repos/demo/app/compare/main...{HEAD}\\ *) cat compare.json ;;\n api\\ repos/demo/app/pulls/42/files?per_page=100* ) cat files.json ;;\n *) exit 1 ;;\nesac\n"
            ),
            0o755,
        );
        put(
            &root.join("compare.json"),
            &format!(
                r#"{{"status":"ahead","behind_by":0,"base_sha":"{OLD}","merge_base_sha":"{OLD}"}}"#
            ),
        );
        assert_eq!(show(root, true).reason, "type_personal");
        put(
            &root.join("compare.json"),
            &format!(
                r#"{{"status":"diverged","behind_by":1,"base_sha":"{OLD}","merge_base_sha":"{HEAD}"}}"#
            ),
        );
        refused(root, true, "base_behind");
    }

    #[test]
    fn type_policy_reads_the_cached_factory_and_published_loop_record() {
        let dir = typed_setup("personal");
        let root = dir.path();
        let skills = root.join("skills");
        put(
            &skills.join("factory/factory.yaml"),
            "not the committed factory",
        );
        loop_text(
            root,
            &(stage("review", "publish", HEAD) + &check("gate", HEAD, "pass", "publish")),
        );
        git(root, &["add", "builds/demo-1/loop.md"]);
        git_out(root, &["commit", "-qm", "publish loop"]);
        git(
            root,
            &[
                "update-ref",
                "refs/remotes/origin/chore/demo-1-records-2",
                "HEAD",
            ],
        );
        fs::remove_file(root.join("builds/demo-1/loop.md")).unwrap();
        assert_eq!(show(root, true).reason, "type_personal");
        git(&skills, &["update-ref", "-d", "refs/remotes/origin/main"]);
        refused(root, true, "missing");
    }

    fn set_type(root: &Path, kind: &str, owner: bool) -> std::process::Output {
        let mut command = docket(root);
        command.args(["project-type", kind]);
        if owner {
            command.arg("--owner");
        }
        command.output().expect("project-type")
    }

    #[test]
    fn the_owner_command_changes_the_rule_the_next_verdict_uses_and_agents_cannot() {
        let dir = typed_setup("production");
        let root = dir.path();
        let shared = fs::read_to_string(root.join("docket/projects.toml")).unwrap();
        loop_text(root, &check("gate", HEAD, "pass", "publish"));
        refused(root, true, "missing");

        let refusal = set_type(root, "prototyping", false);
        assert!(!refusal.status.success());
        assert!(
            String::from_utf8(refusal.stderr)
                .unwrap()
                .contains("--owner")
        );
        refused(root, true, "missing");

        let unknown = set_type(root, "staging", true);
        assert!(!unknown.status.success());
        assert!(!root.join("docket/projects.local.toml").exists());

        let out = set_type(root, "prototyping", true);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(show(root, true).reason, "type_prototyping");
        assert_eq!(
            routing(root),
            "{\"project_type\":\"prototyping\",\"needs_review\":false}\n"
        );
        assert_eq!(
            fs::read_to_string(root.join("docket/projects.toml")).unwrap(),
            shared
        );

        let out = set_type(root, "production", true);
        assert!(out.status.success(), "{out:?}");
        refused(root, true, "missing");
    }

    #[test]
    fn prototyping_needs_only_the_gate_at_head() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        loop_text(root, &stage("build", "review", OLD));
        refused(root, true, "missing");
        loop_text(root, &stage("build", "review", HEAD));
        assert_eq!(show(root, true).reason, "type_prototyping");
    }

    #[test]
    fn typed_rules_refuse_protected_paths_including_renames_and_one_way_doors() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        put(
            &root.join("docket/projects.local.toml"),
            "[[repos]]\nkey = 'app'\nprotected_paths = ['infra/guard.py']\n",
        );
        for files in [
            r#"[{"filename":".factory/rules.toml"}]"#,
            r#"[{"filename":"infra/guard.py"}]"#,
            r#"[{"filename":"docs/renamed.md","previous_filename":".factory/manifest.yml"}]"#,
            "[]",
        ] {
            put(&root.join("files.json"), files);
            refused(root, true, "missing");
        }
        put(&root.join("files.json"), r#"[{"filename":"src/app.rs"}]"#);
        assert_eq!(show(root, true).reason, "type_personal");
        typed_pull(root, HEAD, "## Merge Danger\n\n**Door:** one-way\n");
        refused(root, true, "missing");
        receipt(&root.join(".git"), HEAD, HEAD);
        assert_eq!(show(root, true).reason, "owner_approved");
    }

    #[test]
    fn production_keeps_the_exact_prior_json_even_with_a_clean_loop_record() {
        let dir = typed_setup("production");
        let root = dir.path();
        let expected = format!(
            "{{\"version\":1,\"pull\":\"{URL}\",\"head\":\"{HEAD}\",\"approved\":false,\"approved_at\":null,\"reason\":\"missing\"}}\n"
        );
        loop_text(
            root,
            &(stage("build", "review", HEAD)
                + &stage("review", "publish", HEAD)
                + &check("gate", HEAD, "pass", "publish")
                + &check("review", HEAD, "pass", "try-it")),
        );
        for kind in ["production", "unknown"] {
            project_type(root, kind);
            let out = show_output(root);
            assert!(out.status.success());
            assert_eq!(out.stderr, b"");
            assert_eq!(out.stdout, expected.as_bytes());
        }
        fs::remove_file(root.join("docket/projects.toml")).unwrap();
        assert_eq!(show_output(root).stdout, expected.as_bytes());
    }

    // docket-n0r.3: the marker file is what switches a project over; the settings then decide.
    #[test]
    fn a_followed_project_merges_by_its_settings_with_the_same_six_keys() {
        let dir = typed_setup("production");
        let root = dir.path();
        fs::create_dir_all(root.join("tickets")).unwrap();
        put(
            &root.join("tickets/demo-1.md"),
            "---\nid: demo-1\ntitle: \"Work\"\ntype: bug\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-25\nclosed: null\nclose_reason: null\n---\n\n## Visual change\n\nYes\n",
        );
        loop_text(
            root,
            &(stage("build", "review", HEAD)
                + &stage("review", "publish", HEAD)
                + &check("gate", HEAD, "pass", "publish")
                + &check("review", HEAD, "pass", "try-it")),
        );
        let owner = |args: &[&str]| {
            let output = docket(root)
                .args(args)
                .arg("--owner")
                .output()
                .expect("settings");
            assert!(output.status.success(), "{args:?}: {output:?}");
        };
        owner(&["settings", "change", "approve=never", "try_it=never"]);
        owner(&["settings", "preview"]);
        owner(&["settings", "save", "--why", "trial"]);
        let copy = docket(root)
            .args(["settings", "rule-copy", "demo-1"])
            .output()
            .expect("rule-copy");
        assert!(copy.status.success(), "{copy:?}");

        let owner_needed = || rules(root).answer.unwrap().approval.owner_needed;
        // No marker: today's rules, exactly.
        assert!(owner_needed());
        assert_eq!(show(root, true).reason, "missing");
        // The marker is presence only; docket-n0r.10 writes `follows\n`.
        put(
            &root.join("docket/settings/projects/app/follows"),
            "follows\n",
        );
        assert!(!owner_needed(), "repo rules must switch with pull show");
        let trial = rules(root)
            .answer
            .unwrap()
            .stages
            .into_iter()
            .find(|s| s.stage == "try-it")
            .unwrap();
        assert!(!trial.applies);
        assert_eq!(trial.why.value, "never");
        let decision = show(root, true);
        assert_eq!(decision.reason, "settings_allowed");
        assert!(decision.approved);
        assert!(decision.approved_at.is_none());
        // Approve set back to always after the build started: the copy still lets it through only
        // if the stricter of the two does, and `always` is stricter.
        owner(&["settings", "change", "approve=always"]);
        owner(&["settings", "preview"]);
        owner(&["settings", "save", "--why", "tighten"]);
        assert_eq!(show(root, true).reason, "missing");
    }

    fn move_pull_cases(root: &Path, kind: &str, production: bool, moved: bool, log: &str) {
        for changed in ["src/app.rs", "schema/table.txt"] {
            put(
                &root.join("files.json"),
                &format!(r#"[{{"filename":"{changed}"}}]"#),
            );
            let allowed = !production && changed == "src/app.rs";
            let verdict = show(root, true);
            assert_eq!(
                verdict.approved, allowed,
                "{kind}: {changed}, moved={moved}: {verdict:?}"
            );
            if allowed && moved {
                assert_eq!(verdict.reason, "settings_allowed");
            } else if !allowed {
                assert_eq!(verdict.reason, "missing");
            }
        }
        loop_text(root, &stage("build", "publish", HEAD));
        put(&root.join("files.json"), r#"[{"filename":"src/app.rs"}]"#);
        assert_eq!(show(root, true).reason, "missing", "gate missing ({kind})");
        loop_text(root, log);
    }

    #[test]
    fn a_move_preserves_type_stage_and_pull_answers() {
        for (kind, production) in [
            ("'production'", true),
            ("'personal'", false),
            ("'prototyping'", false),
            ("37", true),
        ] {
            let dir = typed_setup("production");
            let root = dir.path().canonicalize().unwrap();
            let data = root.join("docket");
            let checkout = &root;
            put(
                &data.join("projects.toml"),
                &format!(
                    "[[repos]]\nkey = 'app'\npath = {root:?}\ntype = {kind}\nprotected_paths = ['schema/']\n"
                ),
            );
            let log = stage("build", "review", HEAD)
                + &stage("review", "publish", HEAD)
                + &check("gate", HEAD, "pass", "publish")
                + &check("review", HEAD, "pass", "try-it");
            loop_text(checkout, &log);
            let write_ticket = |visual: &str| {
                put(
                    &root.join("tickets/demo-1.md"),
                    &format!(
                        "{}\n## Visual change\n\n{visual}\n",
                        ticket("demo-1", "open", "")
                    ),
                );
            };
            write_ticket("No");
            move_pull_cases(checkout, kind, production, false, &log);
            let stages = |visual| {
                write_ticket(visual);
                rules(checkout).answer.map(|answer| {
                    answer
                        .stages
                        .into_iter()
                        .filter(|s| s.applies)
                        .map(|s| s.stage)
                        .collect::<Vec<_>>()
                })
            };
            let before = [stages("No"), stages("Yes")];
            let project = docket_core::settings::store::migration::Project::at(
                &data,
                &data,
                checkout,
                &[root.join("skills")],
            );
            let now = jiff::Timestamp::now();
            project
                .confirm(&project.compare(now).unwrap(), now)
                .unwrap();
            let after = [stages("No"), stages("Yes")];
            for (old, new) in before.into_iter().zip(after) {
                if kind == "37" {
                    assert!(old.is_none());
                    assert!(new.unwrap().iter().any(|stage| stage == "review"));
                } else {
                    assert_eq!(old, new, "{kind}");
                }
            }
            // The imported paths still apply even if they are no longer in the old registry.
            put(
                &data.join("projects.toml"),
                &format!("[[repos]]\nkey = 'app'\npath = {root:?}\ntype = {kind}\n"),
            );
            write_ticket("No");
            move_pull_cases(checkout, kind, production, true, &log);
            if !production {
                put(
                    &root.join("files.json"),
                    r#"[{"filename":"schema/table.txt"}]"#,
                );
                let approval = read_rules(checkout, &["--pull", URL])
                    .answer
                    .unwrap()
                    .approval;
                assert!(
                    approval.owner_needed,
                    "repo rules sees the imported folders ({kind})"
                );
            }
        }
    }

    fn risky_skip() -> String {
        "- Stage log: {\"kind\":\"event\",\"event\":\"skipped\",\"skipped\":\"review\",\"setting\":\"review\",\"value\":\"risky\"}\n".to_owned()
    }

    fn skipped_review_log(extra: &str) -> String {
        stage("build", "publish", HEAD)
            + &risky_skip()
            + &check("gate", HEAD, "pass", "publish")
            + extra
    }

    fn pull_with_ticket() -> tempfile::TempDir {
        let dir = typed_setup("personal");
        put(
            &dir.path().join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        dir
    }

    fn cache_records(root: &Path, path: &str) {
        git(root, &["add", path]);
        git_out(root, &["commit", "-qm", "record the work"]);
        git(
            root,
            &[
                "update-ref",
                "refs/remotes/origin/chore/demo-1-records",
                "HEAD",
            ],
        );
    }

    fn cache_loop(root: &Path) {
        cache_records(root, "builds/demo-1/loop.md");
        fs::remove_dir_all(root.join("builds")).unwrap();
    }

    #[test]
    fn a_scheduled_pull_waits_for_the_current_head_and_close_out() {
        use docket_core::{
            Repository,
            column::{Actor, Change, Column, Event, Run},
        };
        let dir = pull_with_ticket();
        let root = dir.path();
        put(
            &root.join("tickets/demo-2.md"),
            &ticket("demo-2", "open", "demo-1"),
        );
        cache_records(root, "tickets");
        let move_card = |id, expected, cause, actor, public_reason| {
            Repository::move_column(
                root,
                id,
                expected,
                Change {
                    cause,
                    actor,
                    run: Run::Idle,
                    public_reason,
                    at: jiff::Timestamp::now(),
                },
            )
            .expect("move card")
        };
        let ready = move_card("demo-1", None, Event::Schedule, Actor::Owner, None);
        move_card(
            "demo-1",
            Some(&ready),
            Event::PickUp,
            Actor::Coordinator,
            None,
        );
        move_card(
            "demo-2",
            None,
            Event::ScheduleBlocked,
            Actor::Owner,
            Some("Waiting for demo-1"),
        );
        let card = |id| {
            Repository::load(root)
                .unwrap()
                .get(id)
                .unwrap()
                .column_move()
                .unwrap()
                .clone()
        };
        refused(root, true, "missing");
        let wait = card("demo-1");
        assert_eq!(wait.column(), Column::Blocked);
        assert_eq!(wait.pull(), Some(URL));
        refused(root, true, "missing");
        assert_eq!(
            card("demo-1"),
            wait,
            "a repeated observation does not move the card"
        );
        receipt(&root.join(".git"), HEAD, HEAD);
        assert!(show(root, true).approved);
        assert_eq!(card("demo-1").column(), Column::Ready);
        write_gate(root, HEAD, "fail");
        let failed_gate = card("demo-1");
        assert_eq!(failed_gate.column(), Column::Blocked);
        assert!(
            show(root, true).approved,
            "board telemetry is not a merge rule"
        );
        assert_eq!(card("demo-1"), failed_gate);
        write_gate(root, HEAD, "pass");
        assert_eq!(card("demo-1").column(), Column::Ready);

        typed_pull(root, OLD, "");
        refused(root, true, "stale");
        assert_eq!(card("demo-1").column(), Column::Blocked);
        receipt(&root.join(".git"), OLD, OLD);
        assert!(show(root, true).approved);
        assert_eq!(card("demo-1").column(), Column::Ready);
        for name in ["production.json", "live.json"] {
            let path = root.join(name);
            put(
                &path,
                &fs::read_to_string(&path).unwrap().replace("OPEN", "MERGED"),
            );
        }
        refused(root, true, "closed");
        assert_eq!(card("demo-1").column(), Column::Review);
        assert_eq!(card("demo-2").column(), Column::Blocked);
        assert!(
            docket(root)
                .args(["close", "demo-1", "--reason", "Install verified"])
                .output()
                .unwrap()
                .status
                .success()
        );
        assert_eq!(card("demo-1").column(), Column::Done);
        assert_eq!(card("demo-2").column(), Column::Ready);
    }

    #[test]
    fn owner_approval_counts_on_a_planning_pull_with_no_cached_loop() {
        let dir = pull_with_ticket();
        let root = dir.path();
        cache_records(root, "tickets/demo-1.md");
        refused(root, true, "missing");
        receipt(&root.join(".git"), HEAD, HEAD);
        let decision = show(root, true);
        assert_eq!(decision.reason, "owner_approved");
        assert!(decision.approved);
        assert_eq!(decision.head.as_deref(), Some(HEAD));
    }

    #[test]
    fn malformed_cached_loop_entries_refuse_owner_approval() {
        #[derive(Debug)]
        enum Entry {
            Symlink,
            Tree,
            InvalidUtf8,
            UnparseableStage,
        }

        for entry in [
            Entry::Symlink,
            Entry::Tree,
            Entry::InvalidUtf8,
            Entry::UnparseableStage,
        ] {
            let dir = pull_with_ticket();
            let root = dir.path();
            let path = root.join("builds/demo-1/loop.md");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            match entry {
                Entry::Symlink => symlink("missing.md", &path).unwrap(),
                Entry::Tree => put(&path.join("file.md"), "not a loop"),
                Entry::InvalidUtf8 => fs::File::create(&path).unwrap().write_all(&[0xff]).unwrap(),
                Entry::UnparseableStage => loop_text(root, "- Stage log: {not json\n"),
            }
            cache_loop(root);
            receipt(&root.join(".git"), HEAD, HEAD);
            let decision = show(root, true);
            assert_eq!(decision.reason, "review_skipped", "{entry:?}");
            assert!(!decision.approved, "{entry:?}");
        }
    }

    #[test]
    fn cached_risky_review_skip_refuses_until_review_passes_at_head() {
        for (entry, reason) in [
            (String::new(), "review_skipped"),
            (check("review", HEAD, "pass", "try-it"), "owner_approved"),
        ] {
            let dir = pull_with_ticket();
            let root = dir.path();
            loop_text(root, &skipped_review_log(&entry));
            cache_loop(root);
            receipt(&root.join(".git"), HEAD, HEAD);
            assert_eq!(show(root, true).reason, reason);
        }
    }

    // docket-n0r.14: review skipped as not risky, then review applies at the pull request.
    // Matches skills' sk-04s.10 (`closeout.py approved`): the owner's Approve does not override it.
    #[test]
    fn a_review_skipped_as_risky_refuses_when_review_applies_at_the_pull_request() {
        let dir = typed_setup("personal");
        let root = dir.path();
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        loop_text(root, &skipped_review_log(""));
        refused(root, true, "missing");
        // The owner's Approve at the pinned head does not override it.
        receipt(&root.join(".git"), HEAD, HEAD);
        refused(root, true, "review_skipped");
    }

    fn followed_skip(root: &Path, review: &str) {
        put(
            &root.join("tickets/demo-1.md"),
            &(ticket("demo-1", "open", "") + "\n## Visual change\n\nNo\n"),
        );
        let settings_to_save = ["settings", "change", review, "install=never", "--owner"];
        for args in [
            settings_to_save.as_slice(),
            &["settings", "preview", "--owner"],
            &["settings", "save", "--owner"],
        ] {
            let output = docket(root).args(args).output().unwrap();
            assert!(output.status.success(), "{args:?}: {output:?}");
        }
        put(
            &root.join("docket/settings/projects/app/follows"),
            "follows\n",
        );
        loop_text(root, &skipped_review_log(""));
        receipt(&root.join(".git"), HEAD, HEAD);
    }

    fn review_applies_at_pull(root: &Path) -> bool {
        read_rules(root, &["--pull", URL])
            .answer
            .expect("rules answer")
            .stages
            .into_iter()
            .find(|s| s.stage == "review")
            .expect("Review stage")
            .applies
    }

    #[test]
    fn a_stricter_ticket_rule_refuses_a_skipped_review_at_the_pinned_head() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        followed_skip(root, "review=never");
        assert!(!review_applies_at_pull(root));
        assert_eq!(show(root, true).reason, "owner_approved");

        let output = docket(root)
            .args(["ticket-rules", "set", "demo-1", "review=always"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(review_applies_at_pull(root));
        let verdict = show(root, true);
        assert_eq!(verdict.head.as_deref(), Some(HEAD));
        assert_eq!(verdict.reason, "review_skipped");
        assert!(!verdict.approved);
    }

    #[test]
    fn only_the_owner_can_loosen_a_ticket_rule_to_keep_a_skipped_review() {
        let dir = typed_setup("personal");
        let root = dir.path();
        followed_skip(root, "review=always");
        let set = ["ticket-rules", "set", "demo-1", "review=never"];
        let output = docket(root).args(set).output().unwrap();
        assert!(!output.status.success(), "{output:?}");
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("Only the owner")
        );
        assert!(review_applies_at_pull(root));
        refused(root, true, "review_skipped");

        let output = docket(root).args(set).arg("--owner").output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(!review_applies_at_pull(root));
        let verdict = show(root, true);
        assert_eq!(verdict.head.as_deref(), Some(HEAD));
        assert_eq!(verdict.reason, "owner_approved");
        assert!(verdict.approved);
    }

    #[test]
    fn an_unreadable_ticket_rule_refuses_a_skipped_review() {
        let dir = typed_setup("prototyping");
        let root = dir.path();
        followed_skip(root, "review=never");
        put(
            &root.join("docket/settings/projects/app/ticket-rules/demo-1.json"),
            "{not json",
        );
        assert!(read_rules(root, &["--pull", URL]).answer.is_none());
        refused(root, true, "review_skipped");
    }

    #[test]
    fn a_review_that_ran_or_does_not_apply_still_merges() {
        let dir = typed_setup("personal");
        let root = dir.path();
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        receipt(&root.join(".git"), HEAD, HEAD);
        // A review pass at the head settles the skip.
        loop_text(
            root,
            &skipped_review_log(&check("review", HEAD, "pass", "try-it")),
        );
        assert_eq!(show(root, true).reason, "owner_approved");
        // A pass at some other head does not.
        let other = "d".repeat(40);
        loop_text(
            root,
            &skipped_review_log(&check("review", &other, "pass", "try-it")),
        );
        refused(root, true, "review_skipped");
        // No skip on record, or a skip for another value: nothing to recheck.
        loop_text(
            root,
            &(stage("build", "publish", HEAD) + &check("gate", HEAD, "pass", "publish")),
        );
        assert_eq!(show(root, true).reason, "owner_approved");
        loop_text(
            root,
            &skipped_review_log("").replace("\"risky\"", "\"never\""),
        );
        assert_eq!(show(root, true).reason, "owner_approved");
        // Review does not apply under prototyping, so the skip stands.
        let proto = typed_setup("prototyping");
        let root = proto.path();
        // A visual change always gets review, so mark the ticket as not visual.
        put(
            &root.join("tickets/demo-1.md"),
            &(ticket("demo-1", "open", "") + "\n## Visual change\n\nNo\n"),
        );
        receipt(&root.join(".git"), HEAD, HEAD);
        loop_text(root, &skipped_review_log(""));
        assert_eq!(show(root, true).reason, "owner_approved");
    }

    #[test]
    fn an_unreadable_stage_log_or_rules_answer_refuses_a_review_skip() {
        let dir = typed_setup("personal");
        let root = dir.path();
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        receipt(&root.join(".git"), HEAD, HEAD);
        loop_text(root, &(skipped_review_log("") + "- Stage log: {not json\n"));
        refused(root, true, "review_skipped");
        // Rules that cannot be read: the project's type is not one the factory knows.
        loop_text(root, &skipped_review_log(""));
        project_type(root, "unknown");
        refused(root, true, "review_skipped");
    }

    #[test]
    fn typed_approval_still_waits_for_the_build_tickets_blockers() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", "demo-2"),
        );
        put(
            &root.join("tickets/demo-2.md"),
            &ticket("demo-2", "open", ""),
        );
        let out = show_output(root);
        assert!(out.status.success(), "{out:?}");
        let blocked: Blocked = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(blocked.reason, "blocked");
        assert!(!blocked.approved);
        assert_eq!(blocked.blockers, ["demo-2"]);
        put(
            &root.join("tickets/demo-2.md"),
            &ticket("demo-2", "closed", ""),
        );
        assert_eq!(show(root, true).reason, "type_personal");
    }

    #[test]
    fn live_head_change_during_file_listing_cannot_issue_a_typed_approval() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        let live = fs::read_to_string(root.join("live.json")).unwrap();
        put(&root.join("later.json"), &live.replace(HEAD, OLD));
        crate::executable::install(
            &root.join("gh"),
            "#!/bin/sh\ncase \"$1\" in\n pr) cat live.json ;;\n api) cp later.json live.json; cat files.json ;;\nesac\n",
            0o755,
        );
        refused(root, true, "missing");
    }

    #[test]
    fn review_carries_through_a_clean_tip_merge_but_gate_must_be_at_the_new_head() {
        let dir = typed_setup("personal");
        let root = dir.path();
        git_out(root, &["branch", "-M", "main"]);
        git(root, &["checkout", "-qb", "feat/demo-1-work"]);
        put(&root.join("app.rs"), "pull work\n");
        git(root, &["add", "app.rs"]);
        git_out(root, &["commit", "-qm", "pull work"]);
        let reviewed = git_out(root, &["rev-parse", "HEAD"]);
        git(root, &["checkout", "-q", "main"]);
        git_out(root, &["commit", "--allow-empty", "-qm", "base moves"]);
        git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git(root, &["checkout", "-q", "feat/demo-1-work"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let merged = git_out(root, &["rev-parse", "HEAD"]);
        let first_round =
            stage("build", "review", &reviewed) + &stage("review", "publish", &reviewed);
        typed_pull(root, &merged, "");
        loop_text(root, &first_round);
        refused(root, true, "missing");
        loop_text(
            root,
            &(first_round.clone() + &stage("build", "review", &merged)),
        );
        assert_eq!(show(root, true).reason, "type_personal");
        git_out(root, &["commit", "--allow-empty", "-qm", "extra commit"]);
        let advanced = git_out(root, &["rev-parse", "HEAD"]);
        typed_pull(root, &advanced, "");
        loop_text(root, &(first_round + &stage("build", "review", &advanced)));
        refused(root, true, "missing");
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    struct Location {
        #[serde(deserialize_with = "Option::deserialize")]
        checkout: Option<std::path::PathBuf>,
        reason: String,
    }

    fn locate(root: &Path, url: &str, expected: Option<&Path>, reason: &str) {
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .args(["pull", "checkout", url, "--json"])
            .output()
            .expect("checkout");
        assert!(output.status.success(), "{output:?}");
        let location: Location = serde_json::from_slice(&output.stdout).expect("location");
        assert_eq!(location.checkout.as_deref(), expected);
        assert_eq!(location.reason, reason);
    }

    #[test]
    fn checkout_matches_the_pull_owner_not_the_fork_or_current_directory() {
        let dir = setup("repos");
        let root = dir.path();
        let fork = tempfile::tempdir().unwrap();
        let other = fork.path();
        checkout(other);
        let config = root.join("docket/config.toml");
        put(&config, &format!("repos = [{root:?}, {other:?}]"));
        locate(root, URL, None, "ambiguous");
        git(
            other,
            &[
                "remote",
                "set-url",
                "origin",
                "https://github.com/fork/app.git",
            ],
        );
        let url = "https://github.com/fork/app/pull/42";
        locate(root, url, Some(&other.canonicalize().unwrap()), "tracked");
        locate(root, URL, Some(&root.canonicalize().unwrap()), "tracked");
        put(&config, &format!("repos = [{root:?}]\nwatch = [{other:?}]"));
        locate(root, url, None, "watch_only");
        locate(
            root,
            "https://github.com/third/app/pull/42",
            None,
            "unconfigured",
        );
        locate(
            root,
            "https://github.com/fork/app/pull/42/files",
            None,
            "wrong_pull",
        );
    }

    fn receipt(root: &Path, key: &str, head: &str) {
        // A later receipt for another head must not supply the live approval time.
        let at = if head == HEAD {
            "2026-12-14T01:00:00.123+01:00"
        } else {
            "2026-12-15T00:00:00Z"
        };
        put(
            &root.join(format!("docket/approvals/demo/app/42/{key}.json")),
            &format!(
                r#"{{"version":1,"pull":"{URL}","head":"{head}","by":"owner","source":"window","at":"{at}"}}"#
            ),
        );
    }

    #[test]
    fn exact_head_in_each_store_leaves_legacy_approval_alone() {
        for mode in ["repos", "watch"] {
            let dir = setup(mode);
            let root = dir.path();
            let store = if mode == "repos" {
                root.join(".git")
            } else {
                root.to_owned()
            };
            receipt(&store, OLD, OLD);
            receipt(&store, HEAD, HEAD);
            let response = show(root, true);
            assert_eq!(
                response,
                Decision {
                    version: 1,
                    pull: URL.into(),
                    head: Some(HEAD.into()),
                    approved: true,
                    approved_at: Some("2026-12-14T00:00:00.123Z".into()),
                    reason: "owner_approved".into()
                }
            );
        }
    }

    fn refused(root: &Path, success: bool, reason: &str) {
        let verdict = show(root, success);
        assert!(!verdict.approved);
        assert_eq!(verdict.approved_at, None);
        assert_eq!(verdict.reason, reason);
    }

    #[test]
    fn unreviewed_pull_has_no_approval_time() {
        let dir = setup("repos");
        refused(dir.path(), true, "missing");
    }

    #[test]
    fn tracked_overlap_does_not_fall_back_to_watch_or_stale_history() {
        let dir = setup("repos");
        let root = dir.path();
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]\nwatch = [{root:?}]"),
        );
        receipt(root, HEAD, HEAD);
        refused(root, true, "missing");
        receipt(&root.join(".git"), OLD, OLD);
        refused(root, true, "stale");
    }

    #[test]
    fn conflicting_claim_for_live_head() {
        let dir = setup("watch");
        let root = dir.path();
        receipt(root, HEAD, HEAD);
        receipt(root, OLD, HEAD);
        refused(root, false, "ambiguous");
    }

    #[test]
    fn linked_checkout_uses_common_directory() {
        let dir = setup("repos");
        let root = dir.path();
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "--allow-empty",
                "-m",
                "empty",
            ],
        );
        git(root, &["worktree", "add", "--detach", "linked"]);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{:?}]", root.join("linked")),
        );
        receipt(&root.join(".git"), HEAD, HEAD);
        assert!(show(root, true).approved);
    }

    #[test]
    fn redirected_directory_is_not_a_receipt_store() {
        let dir = setup("repos");
        let root = dir.path();
        receipt(root, HEAD, HEAD);
        fs::create_dir_all(root.join(".git/docket")).expect("dir");
        symlink(
            root.join("docket/approvals"),
            root.join(".git/docket/approvals"),
        )
        .expect("redirect");
        refused(root, false, "malformed");
    }

    #[test]
    fn origin_with_two_fetch_urls_is_ambiguous() {
        let dir = setup("watch");
        let root = dir.path();
        git(
            root,
            &[
                "remote",
                "set-url",
                "--add",
                "origin",
                "https://github.com/demo/other",
            ],
        );
        receipt(root, HEAD, HEAD);
        refused(root, false, "ambiguous");
    }

    #[test]
    fn ambiguous_origins() {
        let dir = setup("watch");
        let root = dir.path();
        let other = tempfile::tempdir().expect("second");
        checkout(other.path());
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{:?}]\nwatch = [{root:?}]", other.path()),
        );
        receipt(root, HEAD, HEAD);
        refused(root, false, "ambiguous");
    }

    #[test]
    fn unavailable_closed_or_wrong_live_pull() {
        let dir = setup("watch");
        let root = dir.path();
        receipt(root, HEAD, HEAD);
        let gh = root.join("gh");
        let script = fs::read_to_string(&gh).expect("script");
        crate::executable::install(&gh, &script.replace("OPEN", "MERGED"), 0o755);
        refused(root, true, "closed");
        crate::executable::install(&gh, &script.replace("42\",", "420\","), 0o755);
        refused(root, false, "wrong_pull");
        crate::executable::install(&gh, &script.replace(HEAD, "abc"), 0o755);
        refused(root, false, "unavailable");
        crate::executable::install(&gh, "#!/bin/sh\nexit 1\n", 0o755);
        refused(root, false, "unavailable");
    }

    #[test]
    fn question_only_is_history_not_permission() {
        let dir = setup("repos");
        let root = dir.path();
        docket_core::Repository::init(root, "demo").expect("init");
        let store = docket_core::question::Questions::open(root).expect("questions");
        let q = store
            .approve_pull(URL.into(), HEAD)
            .expect("scratch approval");
        refused(root, true, "missing");
        assert!(
            store
                .show(&q.header.id)
                .expect("history")
                .approves(URL, HEAD, false)
        );
    }

    #[test]
    fn legacy_watched_approval_is_preserved_but_never_passes() {
        let dir = setup("watch");
        let root = dir.path();
        put(
            &root.join(format!("docket/pulls/demo/app/42/{HEAD}.json")),
            &format!(
                r#"{{"pull":"{URL}","head":"{HEAD}","evidence":["{URL}"],"kind":"confirm","status":"answered","answer":"accept","by":"owner","source":"window","at":"2026-12-14T00:00:00Z","approved":true}}"#
            ),
        );
        let response = show(root, true);
        assert!(!response.approved);
        assert_eq!(response.reason, "missing");
    }

    #[derive(Deserialize)]
    struct PairListReport {
        gate_enabled: bool,
        pairings: Vec<PairListEntry>,
    }

    #[derive(Deserialize)]
    struct PairListEntry {
        transcript_id: String,
    }

    fn seed_v2_receipt(root: &Path) -> String {
        use docket_core::pull::{
            receipt::{PairedPublish, Store},
            signed::{
                ApprovalJournal, ChallengeTarget, Direction, MemoryKeyProvider, PairTranscript,
                SignedApproveRequest, SignedChallenge, Timestamp, TrustStore,
                pair::{build_record, new_contribution},
            },
        };
        let trust_root = root.join("docket/signed-approval");
        let trust = TrustStore::new(trust_root.clone());
        let journal = ApprovalJournal::new(trust_root);
        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now: Timestamp = "2026-12-17T14:32:00Z".parse().unwrap();
        let mono = std::time::Instant::now();

        let app_c = new_contribution(
            Direction::Approving,
            "my_mac",
            "ep-mac",
            "k-app",
            "store-desktop",
            vec!["app".into()],
            &app_keys,
        )
        .unwrap();
        let rec_c = new_contribution(
            Direction::Recording,
            "desktop",
            "ep-desk",
            "k-rec",
            "store-desktop",
            vec!["app".into()],
            &rec_keys,
        )
        .unwrap();
        let transcript = PairTranscript::build(
            1,
            app_c.clone(),
            &app_c.commitment().unwrap(),
            rec_c.clone(),
            &rec_c.commitment().unwrap(),
            now,
        )
        .unwrap();
        let ac = transcript.sign_confirmation(&app_keys, "k-app").unwrap();
        let rc = transcript.sign_confirmation(&rec_keys, "k-rec").unwrap();
        let app_pair = build_record(
            &transcript,
            Direction::Approving,
            "k-app",
            ac.clone(),
            rc.clone(),
        )
        .unwrap();
        let rec_pair = build_record(&transcript, Direction::Recording, "k-rec", ac, rc).unwrap();
        trust.pin(rec_pair.clone()).unwrap();

        let challenge = SignedChallenge::issue(
            &rec_pair,
            ChallengeTarget {
                project: "app".into(),
                target: URL.into(),
                version: "rev-digest".into(),
                id: "act-cli-v2".into(),
                head: HEAD.into(),
            },
            now,
            &rec_keys,
        )
        .unwrap();
        journal
            .record_issued_challenge(challenge.clone(), mono)
            .unwrap();
        let proof = SignedApproveRequest::sign_click(&app_pair, challenge, &app_keys).unwrap();
        let _digest = journal.reserve(&proof, mono).unwrap();

        let store = Store::local(URL, root, false)
            .unwrap()
            .with_trust_root(trust.root().to_path_buf());
        store
            .publish_paired(
                PairedPublish {
                    head: HEAD,
                    at: now,
                    window: "my_mac".into(),
                    proof,
                    key_handle: "k-rec",
                },
                &rec_keys,
                || Ok(()),
            )
            .unwrap();
        journal.mark_committed("act-cli-v2", now).unwrap();
        rec_pair.transcript_id
    }

    #[test]
    fn paired_v2_receipt_keeps_exact_six_key_v1_verdict_and_survives_unpair() {
        #[derive(serde::Deserialize)]
        struct UnpairReport {
            status: docket_core::pull::signed::PairStatus,
        }
        let dir = setup("repos");
        let root = dir.path();
        let transcript_id = seed_v2_receipt(root);
        // Also place an older v1 sibling to test mixed v1 (old head) + v2 (live head).
        receipt(&root.join(".git"), OLD, OLD);

        // `show()` asserts exact six-key v1 schema (`version:1, pull, head, approved, approved_at, reason`).
        let verdict = show(root, true);
        assert_eq!(
            verdict,
            Decision {
                version: 1,
                pull: URL.into(),
                head: Some(HEAD.into()),
                approved: true,
                approved_at: Some("2026-12-17T14:32:00Z".into()),
                reason: "owner_approved".into(),
            }
        );

        let run_cli = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
                .env("HOME", root)
                .env("XDG_DATA_HOME", root)
                .args(args)
                .output()
                .unwrap()
        };

        // `pull pair` without `--list` fails closed under Rule 1 gate; `--list` succeeds.
        assert_eq!(run_cli(&["pull", "pair"]).status.code(), Some(2));
        let listed = run_cli(&["pull", "pair", "--list", "--json"]);
        assert!(listed.status.success(), "{listed:?}");
        let report: PairListReport = serde_json::from_slice(&listed.stdout).unwrap();
        assert!(!report.gate_enabled);
        assert_eq!(report.pairings.len(), 1);
        assert_eq!(
            report.pairings.first().unwrap().transcript_id,
            transcript_id
        );

        // `pull unpair` requires `--owner`.
        let no_owner = run_cli(&["pull", "unpair", &transcript_id, "--epoch", "1"]);
        assert_eq!(no_owner.status.code(), Some(2));

        // Revoking with `--owner` succeeds and already-saved v2 receipt STILL passes `pull show`.
        let unpaired = run_cli(&[
            "pull",
            "unpair",
            &transcript_id,
            "--epoch",
            "1",
            "--owner",
            "--json",
        ]);
        assert!(unpaired.status.success(), "{unpaired:?}");
        let outcome: UnpairReport = serde_json::from_slice(&unpaired.stdout).unwrap();
        assert!(matches!(
            outcome.status,
            docket_core::pull::signed::PairStatus::Revoked { .. }
        ));
        assert!(std::str::from_utf8(&unpaired.stderr).unwrap().contains(
            "Cannot verify key deletion: no hardware key provider is configured on this host"
        ));
        let after_unpair = show(root, true);
        assert!(after_unpair.approved);
        assert_eq!(after_unpair.reason, "owner_approved");

        // Corrupt v2 sibling fails the entire pull closed!
        let v2_path = root.join(format!(".git/docket/approvals/demo/app/42/{HEAD}.json"));
        let original = fs::read_to_string(&v2_path).unwrap();
        put(&v2_path, &original.replace("\"my_mac\"", "\"evil\""));
        refused(root, false, "not_window");
    }

    #[test]
    fn linked_repo_only_approves_its_work_branch() {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).expect("tickets");
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\ncode_repo = './code'\nwork_branch = 'develop'\n",
        );
        git(root, &["add", "docket.toml", "tickets/demo-1.md"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "link",
            ],
        );
        let code = root.join("code");
        fs::create_dir(&code).expect("code");
        checkout(&code);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        let set_base = |base: &str| {
            crate::executable::install(
                &root.join("gh"),
                &format!(
                    concat!(
                        "#!/bin/sh\n",
                        "case \"$*\" in\n",
                        "  'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup')\n",
                        "    echo '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"feat/demo-1-work\",\"baseRefName\":\"{base}\",\"statusCheckRollup\":[{{\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"}}]}}' ;;\n",
                        "  'api repos/demo/app/compare/develop...{HEAD} --hostname github.com --jq {{status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}}')\n",
                        "    echo '{{\"status\":\"ahead\",\"behind_by\":0,\"base_sha\":\"1111111111111111111111111111111111111111\",\"merge_base_sha\":\"1111111111111111111111111111111111111111\"}}' ;;\n",
                        "  *) exit 1 ;;\n",
                        "esac\n"
                    ),
                    URL = URL,
                    HEAD = HEAD,
                    base = base,
                ),
                0o755,
            );
        };
        // Publish a real owner receipt into the ticket checkout while targeting develop.
        docket_core::pull::receipt::Store::local(URL, root, false)
            .expect("store")
            .publish(HEAD)
            .expect("publish");
        assert!(
            !code.join(".git/docket").exists(),
            "nothing is written to the code repo"
        );
        set_base("develop");
        let approved = show(root, true);
        assert!(approved.approved);
        assert_eq!(approved.reason, "owner_approved");
        assert!(approved.approved_at.is_some());
        assert_eq!(approved.head.as_deref(), Some(HEAD));

        // When the pull request's target changes on the forge, the earlier receipt no longer approves.
        set_base("main");
        let rejected = show(root, true);
        assert!(!rejected.approved);
        assert_eq!(rejected.reason, "wrong_target");
        assert_eq!(rejected.approved_at, None);
        assert_eq!(rejected.head.as_deref(), Some(HEAD));

        // A broken code link never falls back to the ticket repo's own origin.
        git(
            root,
            &["remote", "add", "origin", "git@github.com:demo/app.git"],
        );
        fs::remove_dir_all(&code).expect("remove code");
        set_base("develop");
        let broken = show(root, true);
        assert!(!broken.approved);
        assert_eq!(broken.reason, "unconfigured");
        assert_eq!(broken.approved_at, None);
    }

    /// An unlinked project with tickets whose cached origin has `main` and `develop`.
    fn work_branch_project(config: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        checkout(root);
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        put(&root.join("docket.toml"), config);
        git(root, &["add", "docket.toml", "tickets"]);
        cache_origin(root);
        git(root, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        docket_core::pull::receipt::Store::local(URL, root, false)
            .expect("store")
            .publish(HEAD)
            .expect("publish");
        dir
    }

    /// Unlinked projects read no checks: the old field list.
    fn set_unlinked_pr(root: &Path, head_branch: &str, base: &str) {
        crate::executable::install(
            &root.join("gh"),
            &format!(
                "#!/bin/sh\n[ \"$*\" = 'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName' ] || exit 1\necho '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"{head_branch}\",\"baseRefName\":\"{base}\"}}'\n"
            ),
            0o755,
        );
    }

    /// Text output needs a terminal; `script` supplies one.
    fn show_text(root: &Path) -> String {
        let bin = env!("CARGO_BIN_EXE_docket");
        let mut script = Command::new("script");
        // BSD script takes argv after the log path. util-linux -c takes a shell command.
        if cfg!(target_os = "macos") {
            script.args(["-q", "/dev/null", bin, "pull", "show", URL]);
        } else {
            script.env("SHELL", "/bin/sh").env("DOCKET_BIN", bin).args([
                "-qec",
                &format!("\"$DOCKET_BIN\" pull show {URL}"),
                "/dev/null",
            ]);
        }
        let output = script
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .output()
            .expect("show");
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .expect("utf-8")
            .replace("\r\n", "\n")
    }

    #[test]
    fn work_branch_project_approves_only_recorded_pulls_into_it() {
        let configured = work_branch_project("prefix = 'demo'\nwork_branch = 'develop'\n");
        let registered = work_branch_project("prefix = 'demo'\n");
        put(
            &registered.path().join(".git/docket/work-branch"),
            "develop\n",
        );
        for dir in [&configured, &registered] {
            let root = dir.path();
            set_unlinked_pr(root, "feat/demo-1-album", "develop");
            let ok = show(root, true);
            assert!(ok.approved, "{ok:?}");
            assert_eq!(ok.reason, "owner_approved");

            // Into the default branch: refused with the receipt in place.
            set_unlinked_pr(root, "feat/demo-1-album", "main");
            refused(root, true, "wrong_target");
            let text = show_text(root);
            assert!(
                text.contains("Not approved: target branch does not match the work branch"),
                "{text}"
            );

            // Not recorded by docket: neither a build branch for a ticket nor in recorded-pulls.txt.
            set_unlinked_pr(root, "deps/image-decoder-3.2", "develop");
            refused(root, true, "unrecorded");
            set_unlinked_pr(root, "feat/demo-99-missing", "develop");
            refused(root, true, "unrecorded");
        }
    }

    #[test]
    fn approved_epic_closing_pull_targets_the_default_branch() {
        let work_branch = "feat/demo-1-epic";
        let dir = work_branch_project("prefix = 'demo'\nwork_branch = 'feat/demo-1-epic'\n");
        let root = dir.path();
        git(
            root,
            &["update-ref", "refs/remotes/origin/feat/demo-1-epic", "HEAD"],
        );
        set_unlinked_pr(root, work_branch, "main");
        let verdict = show(root, true);
        assert_eq!(verdict.reason, "owner_approved");
        assert!(verdict.approved);

        set_unlinked_pr(root, "feat/demo-1-epic-other", "main");
        refused(root, true, "wrong_target");
    }

    #[test]
    fn record_on_work_branch_stays_visible_when_main_checkout_moves_off_it() {
        let dir = work_branch_project("prefix = 'demo'\nwork_branch = 'develop'\n");
        let root = dir.path();
        // Commit the record on develop, then return the main checkout to its own branch.
        git(root, &["checkout", "-q", "-b", "develop"]);
        put(&root.join("recorded-pulls.txt"), &format!("{URL}\n"));
        git(root, &["add", "recorded-pulls.txt"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "record",
            ],
        );
        git(root, &["checkout", "-q", "-"]);
        assert!(!root.join("recorded-pulls.txt").exists());

        set_unlinked_pr(root, "deps/image-decoder-3.2", "develop");
        let ok = show(root, true);
        assert!(ok.approved, "{ok:?}");
        assert_eq!(ok.reason, "owner_approved");
    }

    #[test]
    fn missing_work_branch_ref_refuses_recorded_url_and_keeps_build_branches() {
        let dir = work_branch_project("prefix = 'demo'\nwork_branch = 'develop'\n");
        let root = dir.path();
        // A record committed on develop, then the local develop ref goes missing.
        git(root, &["checkout", "-q", "-b", "develop"]);
        put(&root.join("recorded-pulls.txt"), &format!("{URL}\n"));
        git(root, &["add", "recorded-pulls.txt"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "record",
            ],
        );
        git(root, &["checkout", "-q", "-"]);
        git(root, &["update-ref", "-d", "refs/heads/develop"]);

        // The recorded-only URL has no committed records to read: refused, naming the branch.
        set_unlinked_pr(root, "deps/image-decoder-3.2", "develop");
        refused(root, true, "unrecorded");
        let text = show_text(root);
        assert!(
            text.contains("Not approved: pull request was not recorded by docket")
                && text.contains("Recorded pulls are read from work branch \"develop\""),
            "{text}"
        );

        // A build branch naming an existing ticket still approves: it needs no committed record.
        set_unlinked_pr(root, "feat/demo-1-album", "develop");
        let ok = show(root, true);
        assert!(ok.approved, "{ok:?}");
        assert_eq!(ok.reason, "owner_approved");
    }

    #[test]
    fn unresolved_work_branch_refuses_with_the_resolution_error() {
        let dir = work_branch_project("prefix = 'demo'\n");
        let root = dir.path();
        set_unlinked_pr(root, "feat/demo-1-album", "main");
        assert!(show(root, true).approved, "{}", show_text(root));

        // Without a cached origin/HEAD the work branch is unknown: fail closed, naming the fix.
        git(
            root,
            &["symbolic-ref", "--delete", "refs/remotes/origin/HEAD"],
        );
        refused(root, true, "work_branch_unresolved");
        let text = show_text(root);
        assert!(
            text.contains("Not approved: could not resolve the work branch: ")
                && text.contains("git remote set-head origin -a"),
            "{text}"
        );

        // A registered work branch missing from cached origin never falls back to the default.
        git(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        put(&root.join(".git/docket/work-branch"), "staging\n");
        refused(root, true, "work_branch_unresolved");
        assert!(show_text(root).contains("missing from the cached branches of origin"));
    }

    #[test]
    fn unlinked_repo_approves_any_target_branch() {
        let dir = setup("repos");
        let root = dir.path();
        docket_core::pull::receipt::Store::local(URL, root, false)
            .expect("store")
            .publish(HEAD)
            .expect("publish");
        let gh = root.join("gh");
        let script = fs::read_to_string(&gh).expect("script");
        crate::executable::install(&gh, &script.replace("\"main\"", "\"release/2.4\""), 0o755);
        let approved = show(root, true);
        assert!(approved.approved);
        assert_eq!(approved.reason, "owner_approved");
    }

    #[test]
    fn linked_repo_requires_recorded_pull_or_build_branch() {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).expect("tickets");
        put(&root.join(".gitignore"), "code/\n");
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        put(
            &root.join("tickets/demo-2.md"),
            &ticket("demo-2", "open", ""),
        );
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\ncode_repo = './code'\nwork_branch = 'develop'\n",
        );
        git(root, &["add", ".gitignore", "docket.toml", "tickets"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "link",
            ],
        );
        let code = root.join("code");
        fs::create_dir(&code).expect("code");
        checkout(&code);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        docket_core::pull::receipt::Store::local(URL, root, false)
            .expect("store")
            .publish(HEAD)
            .expect("publish");
        let set_pr = |head_branch: &str, base: &str| {
            crate::executable::install(
                &root.join("gh"),
                &format!(
                    concat!(
                        "#!/bin/sh\n",
                        "case \"$*\" in\n",
                        "  'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup')\n",
                        "    echo '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"{head_branch}\",\"baseRefName\":\"{base}\",\"statusCheckRollup\":[{{\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"}}]}}' ;;\n",
                        "  'api repos/demo/app/compare/develop...{HEAD} --hostname github.com --jq {{status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}}')\n",
                        "    echo '{{\"status\":\"ahead\",\"behind_by\":0,\"base_sha\":\"1111111111111111111111111111111111111111\",\"merge_base_sha\":\"1111111111111111111111111111111111111111\"}}' ;;\n",
                        "  *) exit 1 ;;\n",
                        "esac\n"
                    ),
                    URL = URL,
                    HEAD = HEAD,
                    head_branch = head_branch,
                    base = base,
                ),
                0o755,
            );
        };

        // Unrecorded non-build branch is refused even with a receipt.
        set_pr("deps/image-decoder-3.2", "develop");
        refused(root, true, "unrecorded");

        // Build branch naming a missing ticket is refused.
        set_pr("feat/demo-99-missing", "develop");
        refused(root, true, "unrecorded");

        // Build branch naming an existing ticket into work_branch passes.
        set_pr("feat/demo-1-album", "develop");
        let ok = show(root, true);
        assert!(ok.approved);
        assert_eq!(ok.reason, "owner_approved");

        // Stacked build branch targeting parent branch is refused until retargeted.
        set_pr("feat/demo-2-export", "feat/demo-1-album");
        refused(root, true, "wrong_target");
        set_pr("feat/demo-2-export", "develop");
        assert!(show(root, true).approved);

        // Uncommitted edit to recorded-pulls.txt does not satisfy the check.
        set_pr("deps/image-decoder-3.2", "develop");
        put(
            &root.join(docket_core::pull::recorded::FILE),
            &format!("{URL}\n"),
        );
        refused(root, true, "unrecorded");
        fs::remove_file(root.join(docket_core::pull::recorded::FILE)).expect("cleanup");

        // Deliberate owner recording commits the line and makes it approvable.
        docket_core::pull::recorded::record_pull(root, URL).expect("record");
        let recorded = show(root, true);
        assert!(recorded.approved);
        assert_eq!(recorded.reason, "owner_approved");
    }

    fn install_linked_rule5_gh(root: &Path, checks_json: &str, compare_json: Option<&str>) {
        let compare_branch = compare_json.map_or_else(
            || "exit 1".to_owned(),
            |body| format!("printf '%s\\n' '{body}'"),
        );
        crate::executable::install(
            &root.join("gh"),
            &format!(
                concat!(
                    "#!/bin/sh\n",
                    "case \"$*\" in\n",
                    "  'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup')\n",
                    "    printf '%s\\n' '{{\"url\":\"{URL}\",\"state\":\"OPEN\",\"headRefOid\":\"{HEAD}\",\"headRefName\":\"feat/demo-1-work\",\"baseRefName\":\"feat/work-branch\",\"statusCheckRollup\":{checks_json}}}' ;;\n",
                    "  'api repos/demo/app/compare/feat%2Fwork-branch...{HEAD} --hostname github.com --jq {{status,behind_by,base_sha:.base_commit.sha,merge_base_sha:.merge_base_commit.sha}}')\n",
                    "    {compare_branch} ;;\n",
                    "  *) exit 1 ;;\n",
                    "esac\n"
                ),
                URL = URL,
                HEAD = HEAD,
                checks_json = checks_json,
                compare_branch = compare_branch,
            ),
            0o755,
        );
    }

    #[test]
    fn linked_repo_requires_passing_checks_and_latest_work_branch() {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir(root.join("tickets")).expect("tickets");
        put(&root.join(".gitignore"), "code/\n");
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\ncode_repo = './code'\nwork_branch = 'feat/work-branch'\n",
        );
        git(root, &["add", ".gitignore", "docket.toml", "tickets"]);
        git(
            root,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "link",
            ],
        );
        let code = root.join("code");
        fs::create_dir(&code).expect("code");
        checkout(&code);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        docket_core::pull::receipt::Store::local(URL, root, false)
            .expect("store")
            .publish(HEAD)
            .expect("publish");

        let latest = "1111111111111111111111111111111111111111";
        let older = "2222222222222222222222222222222222222222";
        let passing = r#"[{"status":"COMPLETED","conclusion":"SUCCESS"},{"state":"SUCCESS"}]"#;
        let up_to_date = format!(
            r#"{{"status":"ahead","behind_by":0,"base_sha":"{latest}","merge_base_sha":"{latest}"}}"#
        );
        let behind = format!(
            r#"{{"status":"diverged","behind_by":1,"base_sha":"{latest}","merge_base_sha":"{older}"}}"#
        );

        install_linked_rule5_gh(root, passing, Some(&up_to_date));
        let ok = show(root, true);
        assert!(ok.approved);
        assert_eq!(ok.reason, "owner_approved");

        for empty in ["[]", "null"] {
            install_linked_rule5_gh(root, empty, Some(&up_to_date));
            refused(root, true, "checks_missing");
        }
        for pending in [
            r#"[{"status":"COMPLETED","conclusion":"SUCCESS"},{"status":"IN_PROGRESS","conclusion":null}]"#,
            r#"[{"state":"PENDING"}]"#,
        ] {
            install_linked_rule5_gh(root, pending, Some(&up_to_date));
            refused(root, true, "checks_pending");
        }
        for failed in [
            r#"[{"status":"COMPLETED","conclusion":"FAILURE"}]"#,
            r#"[{"status":"COMPLETED","conclusion":"SKIPPED"}]"#,
            r#"[{"status":"COMPLETED","conclusion":"NEUTRAL"}]"#,
            r#"[{"status":"IN_PROGRESS"},{"state":"FAILURE"}]"#,
        ] {
            install_linked_rule5_gh(root, failed, Some(&up_to_date));
            refused(root, true, "checks_failed");
        }
        install_linked_rule5_gh(root, passing, Some(&behind));
        refused(root, true, "base_behind");

        install_linked_rule5_gh(root, passing, None);
        refused(root, false, "unavailable");
        install_linked_rule5_gh(
            root,
            passing,
            Some(
                r#"{"status":"ahead","behind_by":1,"base_sha":"1111111111111111111111111111111111111111","merge_base_sha":"2222222222222222222222222222222222222222"}"#,
            ),
        );
        refused(root, false, "unavailable");
    }

    /// docket-0my: an unlinked work-branch project with no receipt. `gh` answers the
    /// records field list from `live.json` and each files page from `pages/N.json`.
    fn records_project(config: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        checkout(root);
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "open", ""),
        );
        put(&root.join("docket.toml"), config);
        git(root, &["add", "docket.toml", "tickets"]);
        cache_origin(root);
        git(root, &["update-ref", "refs/remotes/origin/develop", "HEAD"]);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        crate::executable::install(
            &root.join("gh"),
            &format!(
                concat!(
                    "#!/bin/sh\n",
                    "case \"$*\" in\n",
                    "  'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup,changedFiles') cat live.json ;;\n",
                    "  'api repos/demo/app/pulls/42/files?per_page=100&page='*' --hostname github.com --jq [.[] | {{filename, previous_filename, additions, deletions}}]')\n",
                    "    page=${{2##*page=}}; cat \"pages/$page.json\" ;;\n",
                    "  *) exit 1 ;;\n",
                    "esac\n"
                ),
                URL = URL
            ),
            0o755,
        );
        dir
    }

    fn records_pull(root: &Path, base: &str, checks: &str, files: &[String]) {
        put(
            &root.join("live.json"),
            &format!(
                r#"{{"url":"{URL}","state":"OPEN","headRefOid":"{HEAD}","headRefName":"chore/records","baseRefName":"{base}","statusCheckRollup":{checks},"changedFiles":{}}}"#,
                files.len()
            ),
        );
        let _gone = fs::remove_dir_all(root.join("pages"));
        for (number, page) in (1..).zip(files.chunks(100)) {
            put(
                &root.join(format!("pages/{number}.json")),
                &format!("[{}]", page.join(",")),
            );
        }
    }

    fn changed(path: &str) -> String {
        format!(r#"{{"filename":"{path}","previous_filename":null}}"#)
    }

    #[test]
    fn release_target_refuses_records_and_exact_approval() {
        let dir = records_project(
            "prefix = 'demo'\nrecords_merge = true\nrelease_branches = ['staging']\n",
        );
        let root = dir.path();
        let checks = r#"[{"name":"tests","status":"COMPLETED","conclusion":"SUCCESS"}]"#;
        let files = [changed("tickets/demo-1.md")];
        records_pull(root, "main", checks, &files);
        assert_eq!(show(root, true).reason, "records_only");

        records_pull(root, "staging", checks, &files);
        refused(root, true, "release_branch");
        receipt(&root.join(".git"), HEAD, HEAD);
        refused(root, true, "release_branch");

        // A local edit cannot clear a declaration read from origin/main.
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\nrelease_branches = []\n",
        );
        refused(root, true, "release_branch");
    }

    #[test]
    fn release_declaration_cannot_be_bypassed_by_type_rule() {
        let dir = typed_setup("personal");
        let root = dir.path();
        loop_text(
            root,
            &(stage("build", "review", HEAD) + &stage("review", "publish", HEAD)),
        );
        assert_eq!(show(root, true).reason, "type_personal");
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\nrelease_branches = ['main']\n",
        );
        git(root, &["add", "docket.toml"]);
        cache_origin(root);
        refused(root, true, "release_branch");
    }

    #[test]
    fn release_declaration_cannot_be_bypassed_by_records_merge() {
        let dir =
            records_project("prefix = 'demo'\nrecords_merge = true\nrelease_branches = ['main']\n");
        records_pull(
            dir.path(),
            "main",
            r#"[{"name":"tests","status":"COMPLETED","conclusion":"SUCCESS"}]"#,
            &[changed("tickets/demo-1.md")],
        );
        refused(dir.path(), true, "release_branch");
    }

    #[test]
    fn records_only_pull_merges_into_the_work_branch_without_approve() {
        const PASSING: &str = r#"[{"name":"tests","status":"COMPLETED","conclusion":"SUCCESS"},{"name":"mac","status":"COMPLETED","conclusion":"FAILURE"}]"#;
        let dir = records_project(
            "prefix = 'demo'\nwork_branch = 'develop'\nrecords_merge = true\nadvisory_checks = ['mac']\n",
        );
        let root = dir.path();
        let tickets: Vec<String> = (0..250)
            .map(|n| changed(&format!("tickets/demo-{n}.md")))
            .collect();

        // Allowed: 250 ticket files over three pages, required checks pass, advisory mac fails.
        records_pull(root, "develop", PASSING, &tickets);
        let allowed = show(root, true);
        assert_eq!(
            allowed,
            Decision {
                version: 1,
                pull: URL.into(),
                head: Some(HEAD.into()),
                approved: true,
                approved_at: None,
                reason: "records_only".into(),
            }
        );
        let text = show_text(root);
        assert!(
            text.contains("Allowed without owner approval for ")
                && text.contains("records only: every change is under tickets/ or builds/"),
            "{text}"
        );

        // builds/ alone, and tickets/ mixed with builds/, qualify too.
        let builds: Vec<String> = (0..3)
            .map(|n| changed(&format!("builds/demo-{n}/report.md")))
            .collect();
        records_pull(root, "develop", PASSING, &builds);
        assert_eq!(show(root, true).reason, "records_only");
        let mut both = tickets.clone();
        both.extend(builds.iter().cloned());
        records_pull(root, "develop", PASSING, &both);
        assert_eq!(show(root, true).reason, "records_only");
        // One file outside both trees disqualifies.
        both.push(changed("src/main.rs"));
        records_pull(root, "develop", PASSING, &both);
        refused(root, true, "unrecorded");

        // Any path outside the record trees, including the old side of a rename: as today.
        let mut mixed = tickets.clone();
        mixed.push(changed("docket.toml"));
        records_pull(root, "develop", PASSING, &mixed);
        refused(root, true, "unrecorded");
        records_pull(
            root,
            "develop",
            PASSING,
            &[r#"{"filename":"tickets/demo-1.md","previous_filename":"src/main.rs"}"#.into()],
        );
        refused(root, true, "unrecorded");

        // Another target branch: as today.
        records_pull(root, "main", PASSING, &tickets);
        refused(root, true, "unrecorded");

        // A failing, pending or missing required check refuses.
        for (checks, reason) in [
            (
                r#"[{"name":"tests","status":"COMPLETED","conclusion":"FAILURE"}]"#,
                "checks_failed",
            ),
            (
                r#"[{"name":"tests","status":"IN_PROGRESS","conclusion":null}]"#,
                "checks_pending",
            ),
            (
                r#"[{"name":"mac","status":"COMPLETED","conclusion":"SUCCESS"}]"#,
                "checks_missing",
            ),
            ("[]", "checks_missing"),
        ] {
            records_pull(root, "develop", checks, &tickets);
            refused(root, true, reason);
        }

        // A file list that cannot be read in full refuses as a failed lookup.
        records_pull(root, "develop", PASSING, &tickets);
        fs::remove_file(root.join("pages/3.json")).expect("drop page");
        refused(root, false, "unavailable");
        records_pull(root, "develop", PASSING, &tickets);
        put(
            &root.join("pages/3.json"),
            &format!("[{}]", tickets[..49].join(",")),
        );
        refused(root, false, "unavailable");
        let mut huge = tickets;
        huge.resize(3001, changed("tickets/demo-x.md"));
        records_pull(root, "develop", PASSING, &huge);
        refused(root, false, "unavailable");
    }

    /// The tip of a git command's output, in the fixture's identity.
    fn git_out(root: &Path, args: &[&str]) -> String {
        let result = Command::new("git")
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.org")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.org")
            .args(args)
            .output()
            .expect("git");
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout)
            .expect("utf8")
            .trim()
            .to_owned()
    }

    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Carried {
        version: u8,
        pull: String,
        head: String,
        approved: bool,
        approved_at: String,
        reason: String,
        approved_head: String,
    }

    struct CarryFixture {
        dir: tempfile::TempDir,
        approved: String,
        merged: String,
        old_base: String,
        merged_base: String,
    }

    /// Approved at A, then the coordinator merges the cached base tip.
    fn carry_fixture() -> CarryFixture {
        let dir = tempfile::tempdir().expect("temp");
        let root = dir.path();
        checkout(root);
        put(
            &root.join(".gitignore"),
            "docket/\ngh\nlive.json\nbase.json\ngh.calls\n",
        );
        put(&root.join("a.txt"), "a1\n");
        git_out(root, &["add", "-A"]);
        git_out(root, &["commit", "-qm", "seed"]);
        git_out(root, &["branch", "-M", "main"]);
        let old_base = git_out(root, &["rev-parse", "HEAD"]);
        git_out(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git_out(
            root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        git_out(root, &["checkout", "-qb", "pr"]);
        put(&root.join("a.txt"), "a1 pr\n");
        git_out(root, &["commit", "-qam", "pull request"]);
        let approved = git_out(root, &["rev-parse", "HEAD"]);
        receipt(&root.join(".git"), &approved, &approved);
        git_out(root, &["checkout", "-q", "main"]);
        put(&root.join("b.txt"), "b1\n");
        git_out(root, &["add", "-A"]);
        git_out(root, &["commit", "-qm", "main moves"]);
        let merged_base = git_out(root, &["rev-parse", "HEAD"]);
        git_out(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git_out(root, &["checkout", "-q", "pr"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        let merged = git_out(root, &["rev-parse", "HEAD"]);
        put(
            &root.join("docket/config.toml"),
            &format!("repos = [{root:?}]"),
        );
        crate::executable::install(
            &root.join("gh"),
            &format!(
                "#!/bin/sh\ncase \"$*\" in\n'pr view {URL} --json url,state,headRefOid,headRefName,baseRefName') echo view >> gh.calls; cat live.json ;;\n'api repos/demo/app/git/ref/heads/main --hostname github.com') echo base >> gh.calls; cat base.json ;;\n*) exit 1 ;;\nesac\n"
            ),
            0o755,
        );
        carry_live(root, &merged);
        CarryFixture {
            dir,
            approved,
            merged,
            old_base,
            merged_base,
        }
    }

    fn carry_live(root: &Path, head: &str) {
        put(
            &root.join("live.json"),
            &format!(
                r#"{{"url":"{URL}","state":"OPEN","headRefOid":"{head}","headRefName":"feat/demo-1-work","baseRefName":"main"}}"#
            ),
        );
    }

    fn github_base(root: &Path, sha: &str) {
        put(
            &root.join("base.json"),
            &format!(r#"{{"ref":"refs/heads/main","object":{{"type":"commit","sha":"{sha}"}}}}"#),
        );
    }

    fn gh_calls(root: &Path, expected: &str) {
        assert_eq!(
            fs::read_to_string(root.join("gh.calls")).expect("calls"),
            expected
        );
    }

    fn advance_main(root: &Path) -> String {
        git_out(root, &["checkout", "-q", "main"]);
        git_out(
            root,
            &["commit", "--allow-empty", "-qm", "main moves again"],
        );
        let tip = git_out(root, &["rev-parse", "HEAD"]);
        git_out(root, &["checkout", "-q", "pr"]);
        tip
    }

    #[test]
    fn a_clean_tip_merge_of_a_cached_only_base_commit_is_stale() {
        let fixture = carry_fixture();
        let root = fixture.dir.path();
        github_base(root, &fixture.old_base);
        refused(root, true, "stale");
        gh_calls(root, "view\nbase\n");
    }

    #[test]
    fn a_carry_chain_requires_every_second_parent_on_github() {
        let fixture = carry_fixture();
        let root = fixture.dir.path();
        advance_main(root);
        git_out(root, &["update-ref", "refs/remotes/origin/main", "main"]);
        git_out(
            root,
            &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
        );
        carry_live(root, &git_out(root, &["rev-parse", "HEAD"]));
        github_base(root, &fixture.merged_base);
        refused(root, true, "stale");
        gh_calls(root, "view\nbase\n");
    }

    #[test]
    fn a_clean_tip_merge_with_unreadable_github_base_is_unavailable() {
        let fixture = carry_fixture();
        let root = fixture.dir.path();
        // The fake gh exits nonzero when base.json is absent.
        refused(root, false, "unavailable");
        put(&root.join("base.json"), "not JSON");
        refused(root, false, "unavailable");
        put(
            &root.join("base.json"),
            &format!(
                r#"{{"ref":"refs/heads/other","object":{{"type":"commit","sha":"{}"}}}}"#,
                fixture.merged_base
            ),
        );
        refused(root, false, "unavailable");
        // GitHub's pin is valid but the object is absent locally.
        github_base(root, HEAD);
        refused(root, false, "unavailable");
        gh_calls(root, "view\nbase\nview\nbase\nview\nbase\nview\nbase\n");
    }

    #[test]
    fn a_clean_tip_merge_carries_the_approval_and_names_the_approved_head() {
        let CarryFixture {
            dir,
            approved,
            merged,
            merged_base,
            ..
        } = carry_fixture();
        let root = dir.path();
        github_base(root, &merged_base);
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .args(["pull", "show", URL, "--json"])
            .output()
            .expect("show");
        assert!(output.status.success(), "{output:?}");
        let carried: Carried = serde_json::from_slice(&output.stdout).expect("json");
        assert_eq!(
            carried,
            Carried {
                version: 1,
                pull: URL.into(),
                head: merged.clone(),
                approved: true,
                approved_at: "2026-12-15T00:00:00Z".into(),
                reason: "approval_carried".into(),
                approved_head: approved.clone(),
            }
        );
        // The merge still carries after GitHub's base advances to a known descendant.
        github_base(root, &advance_main(root));
        let text = show_text(root);
        assert!(
            text.contains(&format!(
                "Approved by owner for {approved}, carried to {merged}"
            )),
            "{text}"
        );

        // An extra commit after the merge: stale, with the six keys unchanged.
        put(&root.join("b.txt"), "b1 more\n");
        git_out(root, &["commit", "-qam", "more"]);
        carry_live(root, &git_out(root, &["rev-parse", "HEAD"]));
        refused(root, true, "stale");
        // The approved head itself still reads owner_approved, without approved_head.
        carry_live(root, &approved);
        let exact = show(root, true);
        assert_eq!(exact.reason, "owner_approved");
        gh_calls(root, "view\nbase\nview\nbase\nview\nview\n");
    }

    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Blocked {
        version: u8,
        pull: String,
        head: String,
        approved: bool,
        #[serde(deserialize_with = "Option::deserialize")]
        approved_at: Option<String>,
        reason: String,
        blockers: Vec<String>,
    }

    fn ticket(id: &str, status: &str, blocked_by: &str) -> String {
        let closed = if status == "closed" {
            "closed: 2026-12-19\nclose_reason: \"done\""
        } else {
            "closed: null\nclose_reason: null"
        };
        format!(
            "---\nid: {id}\ntitle: \"Work\"\ntype: task\nstatus: {status}\npriority: 2\n\
             parent: null\nblocked_by: [{blocked_by}]\nrelated: []\nsupersedes: []\n\
             discovered_from: null\nlabels: []\ncreated: 2026-12-12\n{closed}\n---\n\nHello.\n"
        )
    }

    /// docket-p9m.10: the pull request's ticket (`feat/demo-1-work`) waits on other-1 in another
    /// configured repo. Approve at the head does not override it; closing it is enough.
    #[test]
    fn an_open_foreign_blocker_blocks_an_approved_pull_until_it_closes() {
        let dir = setup("repos");
        let root = dir.path();
        let other_dir = tempfile::tempdir().expect("temp");
        let other = other_dir.path();
        git(other, &["init", "-q"]);
        put(&other.join("docket.toml"), "prefix = 'other'\n");
        put(
            &other.join("tickets/other-1.md"),
            &ticket("other-1", "open", ""),
        );
        put(&root.join("docket.toml"), "prefix = 'demo'\n");
        put(
            &root.join("tickets/demo-1.md"),
            &ticket("demo-1", "in_progress", "\"other-1\""),
        );
        let config = root.join("docket/config.toml");
        put(&config, &format!("repos = [{root:?}, {other:?}]"));
        receipt(&root.join(".git"), HEAD, HEAD);

        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .args(["pull", "show", URL, "--json"])
            .output()
            .expect("show");
        assert!(output.status.success(), "{output:?}");
        let blocked: Blocked = serde_json::from_slice(&output.stdout).expect("json");
        assert_eq!(
            blocked,
            Blocked {
                version: 1,
                pull: URL.into(),
                head: HEAD.into(),
                approved: false,
                approved_at: None,
                reason: "blocked".into(),
                blockers: vec!["other-1".into()],
            }
        );
        let text = show_text(root);
        assert!(
            text.contains(&format!(
                "{URL}: Not approved: the pull request's ticket waits on an open ticket: waiting on other-1"
            )),
            "{text}"
        );

        // Closing the blocker in its own repo turns it into owner_approved, six keys.
        put(
            &other.join("tickets/other-1.md"),
            &ticket("other-1", "closed", ""),
        );
        assert_eq!(show(root, true).reason, "owner_approved");

        // A blocker docket cannot read refuses as unavailable, never approved.
        put(
            &other.join("tickets/other-1.md"),
            &ticket("other-1", "open", ""),
        );
        put(&config, &format!("repos = [{root:?}]"));
        refused(root, false, "unavailable");
    }

    #[test]
    fn records_merge_is_off_unless_committed_on_the_default_branch() {
        let dir = records_project("prefix = 'demo'\nwork_branch = 'develop'\n");
        let root = dir.path();
        // The old field list, as before docket-0my.
        set_unlinked_pr(root, "chore/records", "develop");
        refused(root, true, "unrecorded");
        // Turning it on in the working tree changes nothing.
        put(
            &root.join("docket.toml"),
            "prefix = 'demo'\nwork_branch = 'develop'\nrecords_merge = true\n",
        );
        refused(root, true, "unrecorded");
    }
}
