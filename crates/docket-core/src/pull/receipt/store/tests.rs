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
