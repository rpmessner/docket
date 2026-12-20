use super::*;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const PERSONAL: Policy = Policy {
    rule: Rule::GateAndReview,
    protected: Vec::new(),
};
const PROTOTYPING: Policy = Policy {
    rule: Rule::GateOnly,
    protected: Vec::new(),
};

const fn evidence<'a>(policy: &'a Policy, gate: &'a str, clean: bool, safe: bool) -> Evidence<'a> {
    Evidence {
        policy,
        gate_head: gate,
        review_clean: clean,
        changes_allowed: safe,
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
