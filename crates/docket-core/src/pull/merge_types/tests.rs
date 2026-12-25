use super::*;
use crate::rules::Template;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const PERSONAL: Policy = Policy {
    settings: Settings::template(Template::Personal),
    protected: Vec::new(),
};
const PROTOTYPING: Policy = Policy {
    settings: Settings::template(Template::Prototyping),
    protected: Vec::new(),
};

const fn evidence<'a>(policy: &'a Policy, gate: &'a str, clean: bool, safe: bool) -> Evidence<'a> {
    Evidence {
        policy,
        gate_head: gate,
        review_clean: clean,
        changes: if safe {
            ChangeCheck::Clear
        } else {
            ChangeCheck::ProtectedPath
        },
    }
}

#[test]
fn exact_owner_approval_wins_even_on_a_protected_change() {
    let owner = Allowed::Owner(jiff::Timestamp::UNIX_EPOCH);
    assert_eq!(
        verdict(
            Ok(owner.clone()),
            HEAD,
            Some(evidence(&PERSONAL, HEAD, true, false))
        ),
        Ok(owner)
    );
}

#[test]
fn carried_owner_approval_also_wins_on_a_protected_change() {
    let owner = Allowed::Carried {
        head: OLD.to_owned(),
        at: jiff::Timestamp::UNIX_EPOCH,
    };
    assert_eq!(
        verdict(
            Ok(owner.clone()),
            HEAD,
            Some(evidence(&PERSONAL, HEAD, true, false))
        ),
        Ok(owner)
    );
}

#[test]
fn production_needs_owner_approval() {
    assert_eq!(
        verdict(Err(Verdict::Missing), HEAD, None),
        Err(Verdict::Missing)
    );
}

#[test]
fn protected_paths_and_one_way_doors_need_owner_approval() {
    for rule in [&PERSONAL, &PROTOTYPING] {
        assert_eq!(
            verdict(
                Err(Verdict::Missing),
                HEAD,
                Some(evidence(rule, HEAD, true, false))
            ),
            Err(Verdict::Missing)
        );
    }
}

#[test]
fn personal_accepts_gate_and_review() {
    assert_eq!(
        verdict(
            Err(Verdict::Missing),
            HEAD,
            Some(evidence(&PERSONAL, HEAD, true, true))
        ),
        Ok(Allowed::Personal)
    );
}

#[test]
fn personal_refuses_a_missing_review() {
    for gate in ["", HEAD] {
        assert_eq!(
            verdict(
                Err(Verdict::Missing),
                HEAD,
                Some(evidence(&PERSONAL, gate, false, true))
            ),
            Err(Verdict::Missing)
        );
    }
}

#[test]
fn prototyping_accepts_gate_without_review() {
    assert_eq!(
        verdict(
            Err(Verdict::Missing),
            HEAD,
            Some(evidence(&PROTOTYPING, HEAD, false, true))
        ),
        Ok(Allowed::Prototyping)
    );
}

#[test]
fn prototyping_refuses_a_missing_gate() {
    assert_eq!(
        verdict(
            Err(Verdict::Missing),
            HEAD,
            Some(evidence(&PROTOTYPING, "", false, true))
        ),
        Err(Verdict::Missing)
    );
}

#[test]
fn a_moved_head_does_not_inherit_a_gate() {
    assert_eq!(
        verdict(
            Err(Verdict::Stale),
            HEAD,
            Some(evidence(&PERSONAL, OLD, true, true))
        ),
        Err(Verdict::Stale)
    );
}

fn put(path: impl AsRef<Path>, text: impl AsRef<[u8]>) -> io::Result<()> {
    // Each fixture file is written once, to a scratch folder.
    io::Write::write_all(&mut fs::File::create_new(path)?, text.as_ref())
}

fn skills_with(table: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.test"])
            .args(args)
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    };
    run(&["init", "-q", "-b", "main"]);
    fs::create_dir(dir.path().join("factory")).unwrap();
    put(dir.path().join("factory/factory.yaml"), table).unwrap();
    run(&["add", "."]);
    run(&["commit", "-q", "-m", "x"]);
    run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    run(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
    dir
}

#[test]
fn factory_types_list_the_table_in_order_with_plain_words_and_skip_what_docket_cannot_evaluate() {
    let skills = skills_with(
        "x-house:\n  merge-types:\n    types:\n      production: {owner_approve: true, review: true, gate: full}\n      personal: {owner_approve: false, review: true, gate: full}\n      prototyping: {owner_approve: false, review: false, gate: builds-and-tests}\n      broken: {owner_approve: false, review: true, gate: someday}\n      Bad Key: {owner_approve: true, review: true, gate: full}\n      partial: {owner_approve: true}\n",
    );
    let types = factory_types(skills.path()).unwrap();
    let keys: Vec<_> = types.iter().map(|t| t.key.as_str()).collect();
    assert_eq!(keys, ["production", "personal", "prototyping"]);
    assert_eq!(types[0].name, "Production");
    assert_eq!(types[0].rule, "Needs your Approve before it merges.");
    assert_eq!(
        types[1].rule,
        "Merges once the gate and a review pass at the latest head. No Approve needed."
    );
    assert_eq!(
        types[1].needs,
        "the gate and a review passing at the latest head"
    );
    assert_eq!(
        types[2].rule,
        "Merges once build and tests pass at the latest head. No Approve or review needed."
    );
    assert_eq!(types[2].needs, "build and tests passing at the latest head");
}

#[test]
fn factory_types_follow_the_table_not_a_fixed_list() {
    let skills = skills_with(
        "x-house:\n  merge-types:\n    types:\n      staging: {owner_approve: false, review: true, gate: full}\n",
    );
    let keys: Vec<_> = factory_types(skills.path())
        .unwrap()
        .into_iter()
        .map(|t| t.key)
        .collect();
    assert_eq!(keys, ["staging"]);
    assert!(factory_types(skills_with("not: [valid").path()).is_none());
}
