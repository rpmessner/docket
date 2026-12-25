//! docket-n0r.1: today's answers, saved before the rules moved behind `rules::answer`.
//! `tests/fixtures/rules-baseline.txt` holds one line per case; every line must keep its answer.
use super::*;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/rules-baseline.txt"
);

fn policy(kind: &str) -> Option<Policy> {
    let rule = match kind {
        "personal" => Rule::GateAndReview,
        "prototyping" => Rule::GateOnly,
        _ => return None,
    };
    Some(Policy {
        rule,
        protected: Vec::new(),
    })
}

fn name(result: &Result<Allowed, Verdict>) -> String {
    match result {
        Ok(Allowed::Owner(_)) => "owner_approved".into(),
        Ok(Allowed::Carried { .. }) => "approval_carried".into(),
        Ok(Allowed::Personal) => "type_personal".into(),
        Ok(Allowed::Prototyping) => "type_prototyping".into(),
        Ok(Allowed::Records) => "records_only".into(),
        Err(reason) => format!("refused:{reason:?}"),
    }
}

/// The verdict for every combination of what an open pull request can show at merge time.
fn verdict_lines() -> Vec<String> {
    let owner = Allowed::Owner(jiff::Timestamp::UNIX_EPOCH);
    let carried = Allowed::Carried {
        head: OLD.to_owned(),
        at: jiff::Timestamp::UNIX_EPOCH,
    };
    let approvals = [
        ("owner", Ok(owner)),
        ("carried", Ok(carried)),
        ("missing", Err(Verdict::Missing)),
        ("stale", Err(Verdict::Stale)),
        ("unrecorded", Err(Verdict::Unrecorded)),
        ("unavailable", Err(Verdict::Unavailable)),
    ];
    let mut lines = Vec::new();
    for kind in ["production", "personal", "prototyping"] {
        let policy = policy(kind);
        for (label, approval) in &approvals {
            for gate in ["head", "old", "none"] {
                for review in ["clean", "unmet"] {
                    for changes in ["clear", "blocked"] {
                        let evidence = policy.as_ref().map(|policy| Evidence {
                            policy,
                            gate_head: match gate {
                                "head" => HEAD,
                                "old" => OLD,
                                _ => "",
                            },
                            review_clean: review == "clean",
                            changes_allowed: changes == "clear",
                        });
                        let answer = verdict(approval.clone(), HEAD, evidence);
                        lines.push(format!(
                            "verdict type={kind} approval={label} gate={gate} review={review} changes={changes} => {}",
                            name(&answer)
                        ));
                    }
                }
            }
        }
    }
    lines
}

/// The stages a ticket goes through after `prepare`, from the factory blueprint's routes:
/// design only for a visual change, review unless routing says it is not required for a
/// non-visual change, try-it for a visual change that passed review.
fn stage_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for kind in ["production", "personal", "prototyping"] {
        let needs_review = policy(kind).is_none_or(|policy| policy.needs_review());
        for visual in [false, true] {
            let mut stages = Vec::new();
            if visual {
                stages.push("design");
            }
            stages.push("build");
            if needs_review || visual {
                stages.push("review");
            }
            if visual {
                stages.push("try-it");
            }
            stages.push("publish");
            lines.push(format!(
                "stages type={kind} visual={} => {}",
                if visual { "yes" } else { "no" },
                stages.join(" ")
            ));
        }
    }
    lines
}

#[test]
fn todays_answers_are_unchanged() {
    let mut lines = verdict_lines();
    lines.extend(stage_lines());
    let now = format!("{}\n", lines.join("\n"));
    let saved = fs::read_to_string(FIXTURE).unwrap();
    assert_eq!(saved, now);
}
