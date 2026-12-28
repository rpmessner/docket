use super::*;
use crate::pull::receipt::ChangeCheck;
use crate::pull::records::ChangedFile;
use std::{io::Write as _, process::Command};

const URL: &str = "https://github.com/example/project/pull/42";
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BRANCH: &str = "feat/demo-1-work";
const FACTORY: &str = "\
x-house:
  merge-types:
    protectedPaths: [.factory/]
    types:
      personal: {owner_approve: false, review: true, gate: full}
      prototyping: {owner_approve: false, review: false, gate: builds-and-tests}
";

fn git(root: &Path, args: &[&str]) -> String {
    let result = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.org")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.org")
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{args:?}: {:?}", result.stderr);
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn put(path: impl AsRef<Path>, text: &str) {
    fs::File::create(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

struct Fixture {
    temp: tempfile::TempDir,
    store: Store<'static>,
}

impl Fixture {
    fn new(kind: &str) -> Self {
        Self::with_factory(kind, FACTORY)
    }

    fn with_factory(kind: &str, factory: &str) -> Self {
        Self::build(kind, factory, false)
    }

    /// A project whose merges follow its settings: `settings()` holds them, and the ticket
    /// `demo-1` is a bug that says it is not a visual change.
    fn following() -> Self {
        let fixture = Self::build("personal", FACTORY, true);
        fs::create_dir_all(fixture.temp.path().join("tickets")).unwrap();
        put(
            fixture.temp.path().join("tickets/demo-1.md"),
            "---\nid: demo-1\ntitle: \"Work\"\ntype: bug\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-25\nclosed: null\nclose_reason: null\n---\n\n## Visual change\n\nNo\n",
        );
        fixture
    }

    fn data(&self) -> PathBuf {
        self.temp.path().join("data")
    }

    fn settings(&self) -> crate::settings::Store {
        crate::settings::Store::at(&self.data(), "proj").unwrap()
    }

    fn build(kind: &str, factory: &str, follow: bool) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        git(&root, &["init", "-qb", "main"]);
        git(
            &root,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/example/project.git",
            ],
        );
        put(root.join("docket.toml"), "prefix = 'demo'\n");
        fs::create_dir(root.join("factory")).unwrap();
        put(root.join("factory/factory.yaml"), factory);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-qm", "fixture"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(
            &root,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        let store = Store::local(URL, &root, false)
            .unwrap()
            .with_trust_root(root.join("trust"));
        store
            .type_policy
            .set(ProjectPolicy {
                kind: ProjectType::from_kind(kind),
                policy: FactoryPolicy::load(&root, kind, Vec::new())
                    .and_then(FactoryPolicy::into_typed),
                follows: follow.then(|| Follows {
                    settings: crate::settings::Store::at(&temp.path().join("data"), "proj")
                        .unwrap(),
                    factory: Some(root.clone()),
                    legacy_protected: Some(Vec::new()),
                }),
            })
            .unwrap();
        Self { temp, store }
    }

    fn log(&self, entries: &str) {
        let build = self.temp.path().join("builds/demo-1");
        fs::create_dir_all(&build).unwrap();
        put(
            build.join("loop.md"),
            &format!("- Tickets: demo-1\n- Branch: {BRANCH}\n{entries}"),
        );
    }

    fn evaluate<'a>(
        &'a self,
        oid: &'a str,
        body: Option<&str>,
        files: impl Fn() -> FileList,
    ) -> MergeEvaluation<'a> {
        let head = PullHead::new(oid, BRANCH, "main");
        let freshness = || panic!("unlinked pull does not need linked freshness");
        let base_tip = || panic!("no owner carry in this fixture");
        let changes = || PullChanges {
            body,
            files: files(),
        };
        let evaluation = self
            .store
            .merge_evaluation(head, freshness, base_tip, &[], changes);
        assert_eq!(evaluation.pull, URL);
        assert_eq!(evaluation.head, oid);
        assert_eq!(
            evaluation.verdict,
            self.store
                .merge_verdict(head, freshness, base_tip, &[], changes)
        );
        evaluation
    }
}

fn file(path: &str) -> FileList {
    FileList::Complete(vec![ChangedFile {
        filename: path.to_owned(),
        previous_filename: None,
        ..Default::default()
    }])
}

fn check(kind: &str, oid: &str, result: &str) -> String {
    format!(
        "- Stage log: {{\"kind\":\"check\",\"check\":\"{kind}\",\"head\":\"{oid}\",\"result\":\"{result}\"}}\n"
    )
}

#[test]
fn personal_requirements_drop_away_as_exact_head_checks_pass() {
    let fixture = Fixture::new("personal");
    let gate_pass = check("gate", HEAD, "pass");
    let all_pass = gate_pass.clone() + &check("review", HEAD, "pass");
    for (log, gate, review, verdict) in [
        (
            "",
            Requirement::Unmet,
            Requirement::Unmet,
            Err(Verdict::Missing.into()),
        ),
        (
            &gate_pass,
            Requirement::Satisfied,
            Requirement::Unmet,
            Err(Verdict::Missing.into()),
        ),
        (
            &all_pass,
            Requirement::Satisfied,
            Requirement::Satisfied,
            Ok(Allowed::Personal),
        ),
    ] {
        fixture.log(log);
        let evaluation = fixture.evaluate(HEAD, Some(""), || file("src/app.rs"));
        assert_eq!(evaluation.verdict, verdict);
        assert_eq!(
            evaluation.typed,
            TypedPolicy::Evaluated {
                gate,
                review: Some(review),
                changes: ChangeCheck::Clear
            }
        );
        assert_eq!(evaluation.project_type, ProjectType::Personal);
    }
}

#[test]
fn prototyping_waits_only_for_gate() {
    let fixture = Fixture::new("prototyping");
    let evaluation = fixture.evaluate(HEAD, Some(""), || file("src/app.rs"));
    assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
    assert_eq!(evaluation.project_type, ProjectType::Prototyping);
    assert_eq!(
        evaluation.typed,
        TypedPolicy::Evaluated {
            gate: Requirement::Unmet,
            review: None,
            changes: ChangeCheck::Clear
        }
    );
}

#[test]
fn terminal_change_refusals_are_positive_even_before_gate_passes() {
    let fixture = Fixture::new("personal");
    fixture.log("");
    for (body, path, previous, expected) in [
        (
            Some(""),
            "src/app.rs",
            Some(".factory/config"),
            ChangeCheck::ProtectedPath,
        ),
        (
            Some("**Door:** one-way"),
            "src/app.rs",
            None,
            ChangeCheck::OneWay,
        ),
        (None, "src/app.rs", None, ChangeCheck::Unreadable),
        (
            Some(""),
            "../.factory/config",
            None,
            ChangeCheck::Unreadable,
        ),
    ] {
        let evaluation = fixture.evaluate(HEAD, body, || {
            FileList::Complete(vec![ChangedFile {
                filename: path.to_owned(),
                previous_filename: previous.map(str::to_owned),
                ..Default::default()
            }])
        });
        assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
        assert_eq!(
            evaluation.typed,
            TypedPolicy::Evaluated {
                gate: Requirement::Unmet,
                review: Some(Requirement::Unmet),
                changes: expected
            }
        );
    }
}

#[test]
fn unreadable_checks_are_not_unmet_evidence() {
    let fixture = Fixture::new("personal");
    fixture.log("- Stage log: {invalid JSON}\n");
    let evaluation = fixture.evaluate(HEAD, Some(""), || FileList::Unreadable);
    assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
    assert_eq!(
        evaluation.typed,
        TypedPolicy::Evaluated {
            gate: Requirement::Unreadable,
            review: Some(Requirement::Unreadable),
            changes: ChangeCheck::Unreadable
        }
    );
}

#[test]
fn production_does_not_evaluate_typed_policy() {
    let fixture = Fixture::new("production");
    let evaluation = fixture.evaluate(HEAD, None, || panic!("production does not need files"));
    assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
    assert_eq!(evaluation.project_type, ProjectType::Production);
    assert_eq!(evaluation.typed, TypedPolicy::NotApplicable);
}

#[test]
fn evidence_for_an_older_head_does_not_clear_current_requirements() {
    const MOVED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let fixture = Fixture::new("personal");
    fixture.log(&(check("gate", HEAD, "pass") + &check("review", HEAD, "pass")));
    let evaluation = fixture.evaluate(MOVED, Some(""), || file("src/app.rs"));
    assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
    assert_eq!(
        evaluation.typed,
        TypedPolicy::Evaluated {
            gate: Requirement::Unmet,
            review: Some(Requirement::Unmet),
            changes: ChangeCheck::Clear
        }
    );
}

#[test]
fn owner_approval_is_an_alternate_route_not_a_typed_evaluation() {
    let fixture = Fixture::new("personal");
    fixture.store.publish(HEAD).unwrap();
    let evaluation = fixture.evaluate(HEAD, None, || panic!("the owner route does not need files"));
    assert!(matches!(evaluation.verdict, Ok(Allowed::Owner(_))));
    assert_eq!(evaluation.project_type, ProjectType::Personal);
    assert_eq!(evaluation.typed, TypedPolicy::NotEvaluated);
}

#[test]
fn unknown_type_and_unavailable_factory_are_not_production_or_refusals() {
    for (kind, expected) in [
        ("invalid", ProjectType::Unknown),
        ("personal", ProjectType::Personal),
    ] {
        let fixture = Fixture::with_factory(kind, "not valid policy");
        let evaluation = fixture.evaluate(HEAD, None, || panic!("no policy to check against"));
        assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
        assert_eq!(evaluation.project_type, expected);
        assert_eq!(evaluation.typed, TypedPolicy::PolicyUnavailable);
    }
}

#[test]
fn failed_checks_supersede_passes_without_becoming_unreadable() {
    let fixture = Fixture::new("personal");
    fixture.log(
        &(check("gate", HEAD, "pass")
            + &check("review", HEAD, "pass")
            + &check("gate", HEAD, "fail")
            + &check("review", HEAD, "findings")),
    );
    let evaluation = fixture.evaluate(HEAD, Some(""), || file("src/app.rs"));
    assert_eq!(evaluation.verdict, Err(Verdict::Missing.into()));
    assert_eq!(
        evaluation.typed,
        TypedPolicy::Evaluated {
            gate: Requirement::Unmet,
            review: Some(Requirement::Unmet),
            changes: ChangeCheck::Clear
        }
    );
}

#[test]
fn carried_legacy_review_is_satisfied_at_the_merge_head() {
    let fixture = Fixture::new("personal");
    let root = fixture.temp.path();
    git(root, &["checkout", "-qb", BRANCH]);
    put(root.join("pull.rs"), "pull work\n");
    git(root, &["add", "pull.rs"]);
    git(root, &["commit", "-qm", "pull work"]);
    let reviewed = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    git(root, &["commit", "--allow-empty", "-qm", "base moves"]);
    git(root, &["update-ref", "refs/remotes/origin/main", "main"]);
    git(root, &["checkout", "-q", BRANCH]);
    git(
        root,
        &["merge", "--no-ff", "--no-edit", "-q", "origin/main"],
    );
    let head = git(root, &["rev-parse", "HEAD"]);
    fixture.log(&(format!("- Stage log: {{\"kind\":\"stage\",\"from\":\"review\",\"to\":\"publish\",\"head\":\"{reviewed}\",\"graph\":\"allowed\"}}\n")
        + &check("gate", &head, "pass")));
    let evaluation = fixture.evaluate(&head, Some(""), || file("pull.rs"));
    assert_eq!(evaluation.verdict, Ok(Allowed::Personal));
    assert_eq!(
        evaluation.typed,
        TypedPolicy::Evaluated {
            gate: Requirement::Satisfied,
            review: Some(Requirement::Satisfied),
            changes: ChangeCheck::Clear
        }
    );
}

#[test]
fn release_refusal_means_typed_policy_was_not_evaluated() {
    let fixture = Fixture::new("personal");
    let root = fixture.temp.path();
    put(
        root.join("docket.toml"),
        "prefix = 'demo'\nrelease_branches = ['main']\n",
    );
    git(root, &["add", "docket.toml"]);
    git(root, &["commit", "-qm", "declare release branch"]);
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let evaluation = fixture.evaluate(HEAD, None, || panic!("preflight already refused"));
    assert_eq!(evaluation.verdict, Err(Verdict::ReleaseBranch.into()));
    assert_eq!(evaluation.typed, TypedPolicy::NotEvaluated);
}

// --- a project that follows its settings (docket-n0r.3) ---

fn now() -> jiff::Timestamp {
    "2026-12-25T12:00:00Z".parse().unwrap()
}

impl Fixture {
    /// Saves the project's settings with `edits` applied.
    fn save_settings(&self, edits: &[&str]) {
        let settings = self.settings();
        let edits: Vec<_> = edits
            .iter()
            .map(|e| crate::settings::Edit::parse(e).unwrap())
            .collect();
        // Edits that change nothing leave nothing to save.
        if settings.change(&edits, now()).unwrap() == crate::settings::Phase::Viewing {
            return;
        }
        settings.preview(now()).unwrap();
        settings.save(None, now()).unwrap();
    }

    /// The rules build `demo-1` started under: the settings as saved now.
    fn start_build(&self) {
        self.settings().rule_copy("demo-1", now()).unwrap();
    }

    /// Gate and review passed at the pull request's head.
    fn finished(&self) {
        self.log(&(check("gate", HEAD, "pass") + &check("review", HEAD, "pass")));
    }

    fn follows_verdict(&self, path: &str) -> Result<Allowed, Refused> {
        self.evaluate(HEAD, Some(""), || file(path)).verdict
    }

    fn settings_dir(&self) -> PathBuf {
        self.data().join("settings/projects/proj")
    }
}

fn allowed_by_settings(verdict: &Result<Allowed, Refused>) -> bool {
    matches!(verdict, Ok(Allowed::Settings(_)))
}

fn waits(verdict: &Result<Allowed, Refused>) -> bool {
    *verdict == Err(Verdict::Missing.into())
}

#[test]
fn a_followed_project_that_never_waits_merges_a_plain_fix_and_says_why() {
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.finished();
    let Ok(Allowed::Settings(allowed)) = fixture.follows_verdict("src/app.rs") else {
        panic!("a plain fix under never should merge");
    };
    assert_eq!(allowed.why.value, "never");
}

#[test]
fn approve_changing_after_the_build_starts_never_loosens_it() {
    // Acceptance 3: always -> never, the copy stays and the running build still waits.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=always"]);
    fixture.start_build();
    fixture.save_settings(&["approve=never"]);
    fixture.finished();
    assert!(waits(&fixture.follows_verdict("src/app.rs")));

    // never -> always: the stricter of the two waits.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.save_settings(&["approve=always"]);
    fixture.finished();
    assert!(waits(&fixture.follows_verdict("src/app.rs")));

    // Neither changed: the same build merges.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.finished();
    assert!(allowed_by_settings(&fixture.follows_verdict("src/app.rs")));
}

#[test]
fn a_risky_project_waits_for_a_new_dependency_and_merges_a_plain_fix() {
    // Acceptance 5.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=risky"]);
    fixture.start_build();
    fixture.finished();
    assert!(allowed_by_settings(&fixture.follows_verdict("src/app.rs")));
    assert!(waits(&fixture.follows_verdict("Cargo.toml")));
    assert!(waits(&fixture.follows_verdict("package-lock.json")));
}

#[test]
fn unreadable_settings_follow_the_last_good_copy() {
    // Acceptance 6: the saved settings can't be read, the last good copy is followed.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.finished();
    put(fixture.settings_dir().join("versions/1.json"), "garbage");
    assert!(allowed_by_settings(&fixture.follows_verdict("src/app.rs")));
    // With nothing readable at all, it waits.
    fs::remove_file(fixture.settings_dir().join("last-good.json")).unwrap();
    assert!(waits(&fixture.follows_verdict("src/app.rs")));
}

#[test]
fn merge_without_approve_fetches_stricter_settings_then_uses_the_last_good_copy_offline() {
    let mut fixture = Fixture::following();
    let registry = fixture.temp.path().join("registry");
    fs::create_dir(&registry).unwrap();
    put(
        registry.join("projects.toml"),
        &format!(
            "[[repos]]\nkey = 'proj'\npath = {:?}\n",
            fixture.temp.path()
        ),
    );
    let local = fixture
        .settings()
        .for_checkout(fixture.temp.path(), &registry);
    let other = crate::settings::Store::at(&fixture.data().join("other-machine"), "proj")
        .unwrap()
        .for_checkout(fixture.temp.path(), &registry);
    let remote = tempfile::tempdir_in("/var/tmp").unwrap();
    git(remote.path(), &["init", "--bare", "--quiet"]);
    let url = remote.path().to_str().unwrap();
    local.configure_sync(url, "studio").unwrap();
    other.configure_sync(url, "laptop").unwrap();
    fixture
        .store
        .type_policy
        .get_mut()
        .unwrap()
        .follows
        .as_mut()
        .unwrap()
        .settings = local;
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.finished();
    let local = &fixture
        .store
        .type_policy
        .get()
        .unwrap()
        .follows
        .as_ref()
        .unwrap()
        .settings;
    let now = jiff::Timestamp::now();
    assert_eq!(local.sync(now), crate::settings::SyncStatus::Synced);
    assert_eq!(other.refresh_sync(now), crate::settings::SyncStatus::Synced);
    assert!(allowed_by_settings(&fixture.follows_verdict("src/app.rs")));
    other
        .change(
            &[crate::settings::Edit::Approve(crate::rules::When::Always)],
            now,
        )
        .unwrap();
    other.preview(now).unwrap();
    other.save(None, now).unwrap();
    // Ask the verdict once; the stricter setting on the other machine has not been received locally yet.
    let pull = PullHead::new(HEAD, BRANCH, "main");
    let verdict = || {
        fixture.store.merge_verdict(
            pull,
            || panic!("not linked"),
            || None,
            &[],
            || file("src/app.rs"),
        )
    };
    assert!(waits(&verdict()));
    fs::remove_file(remote.path().join("HEAD")).unwrap();
    assert!(waits(&verdict()));
    assert!(matches!(
        local.cached_merge_reading(now).effective(),
        Some(crate::settings::Effective::LastGood { .. })
    ));
}

#[test]
fn a_followed_build_with_no_rule_copy_waits() {
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.finished();
    assert!(waits(&fixture.follows_verdict("src/app.rs")));
}

#[test]
fn a_followed_build_without_passing_checks_waits() {
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.log("");
    assert!(waits(&fixture.follows_verdict("src/app.rs")));
    fixture.log(&check("gate", HEAD, "pass"));
    assert!(waits(&fixture.follows_verdict("src/app.rs")));
}

#[test]
fn a_followed_project_still_refuses_what_never_merges_unasked() {
    // Protected folders and one-way changes wait whatever Approve says.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=never"]);
    fixture.start_build();
    fixture.finished();
    assert!(waits(&fixture.follows_verdict(".factory/rules.md")));
}

#[test]
fn the_owners_approve_at_the_pinned_head_wins_over_a_settings_wait() {
    // `always` waits for everyone; a risky change under `risky` waits too.
    for (setting, path) in [
        ("approve=always", "src/app.rs"),
        ("approve=risky", "Cargo.toml"),
    ] {
        let fixture = Fixture::following();
        fixture.save_settings(&[setting]);
        fixture.start_build();
        fixture.finished();
        assert!(waits(&fixture.follows_verdict(path)), "{setting} {path}");
        fixture.store.publish(HEAD).unwrap();
        let verdict = fixture.follows_verdict(path);
        assert!(
            matches!(verdict, Ok(Allowed::Owner(_))),
            "{setting} {path}: {verdict:?}"
        );
    }
}

#[test]
fn an_owner_approve_for_an_older_head_does_not_turn_a_settings_wait_into_approved() {
    const MOVED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=always"]);
    fixture.start_build();
    fixture.finished();
    fixture.store.publish(MOVED).unwrap();
    let verdict = fixture.follows_verdict("src/app.rs");
    assert_eq!(verdict, Err(Verdict::Stale.into()), "{verdict:?}");
}

#[test]
fn a_followed_project_names_the_setting_and_risk_that_made_it_wait() {
    // Acceptance 5: the wait says why.
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=risky"]);
    fixture.start_build();
    fixture.finished();
    let head = PullHead::new(HEAD, BRANCH, "main");
    let why = |path: &str| {
        fixture.store.settings_waiting(head, || PullChanges {
            body: Some(""),
            files: file(path),
        })
    };
    let why_dependency = why("Cargo.toml").expect("the dependency makes it wait");
    assert_eq!(why_dependency.value, "risky");
    assert!(
        why_dependency
            .risks
            .iter()
            .any(|counted| counted.risk == crate::rules::Risk::NewDependency)
    );
    // A pull request the settings allow is not waiting.
    assert!(why("src/app.rs").is_none());
}

fn sized(path: &str, additions: Option<u64>, deletions: Option<u64>) -> FileList {
    FileList::Complete(vec![ChangedFile {
        filename: path.to_owned(),
        additions,
        deletions,
        ..Default::default()
    }])
}

/// Whether a risky project with the size tick at 800 makes this pull request wait, and why.
fn size_wait(files: FileList) -> Option<crate::rules::Why> {
    let fixture = Fixture::following();
    fixture.save_settings(&["approve=risky", "checklist=size", "size_over=800"]);
    fixture.start_build();
    fixture.finished();
    let head = PullHead::new(HEAD, BRANCH, "main");
    fixture.store.settings_waiting(head, || PullChanges {
        body: Some(""),
        files,
    })
}

#[test]
fn a_fifty_line_pull_request_merges_without_approve_under_the_size_limit() {
    assert!(size_wait(sized("src/app.rs", Some(30), Some(20))).is_none());
}

#[test]
fn a_pull_request_of_exactly_the_limit_is_not_over_it() {
    assert!(size_wait(sized("src/app.rs", Some(500), Some(300))).is_none());
}

#[test]
fn a_nine_hundred_line_pull_request_waits_and_names_the_size_risk() {
    let why = size_wait(sized("src/app.rs", Some(700), Some(200))).expect("over the limit waits");
    assert!(
        why.risks
            .iter()
            .any(|counted| counted.risk == crate::rules::Risk::Size)
    );
}

#[test]
fn added_and_removed_lines_are_summed_across_files() {
    let files = FileList::Complete(vec![
        ChangedFile {
            filename: "a.rs".into(),
            additions: Some(400),
            deletions: Some(10),
            ..Default::default()
        },
        ChangedFile {
            filename: "b.rs".into(),
            additions: Some(300),
            deletions: Some(100),
            ..Default::default()
        },
    ]);
    assert!(size_wait(files).is_some());
}

fn counted(path: &str, additions: Option<u64>, deletions: Option<u64>) -> ChangedFile {
    ChangedFile {
        filename: path.to_owned(),
        additions,
        deletions,
        ..Default::default()
    }
}

#[test]
fn change_documents_under_builds_do_not_count_toward_the_size() {
    let with_docs = |code: u64, docs: Option<u64>| {
        FileList::Complete(vec![
            counted("src/app.rs", Some(code), Some(0)),
            counted("builds/docket-x/report.md", docs, docs.map(|_| 0)),
            counted("builds/docket-x/pr.md", Some(0), Some(0)),
        ])
    };
    assert!(size_wait(with_docs(50, Some(400))).is_none());
    assert!(size_wait(with_docs(50, None)).is_none());
    assert!(size_wait(with_docs(900, Some(400))).is_some());
    // Only change documents: size 0.
    assert!(
        size_wait(FileList::Complete(vec![counted(
            "builds/docket-x/brief.md",
            Some(900),
            Some(0)
        )]))
        .is_none()
    );
    // A code file without counts still makes the size unknown.
    assert!(
        size_wait(FileList::Complete(vec![
            counted("src/app.rs", None, None),
            counted("builds/docket-x/report.md", Some(1), Some(0)),
        ]))
        .is_some()
    );
}

#[test]
fn a_size_that_cannot_be_read_counts_as_risky() {
    assert!(size_wait(FileList::Unreadable).is_some());
    assert!(size_wait(sized("src/app.rs", None, None)).is_some());
    assert!(size_wait(sized("src/app.rs", Some(1), None)).is_some());
}
