//! docket-n0r.1: today's answers, saved before the rules moved behind `rules::answer`.
//! `tests/fixtures/rules-baseline.txt` holds one line per case; every line must keep its answer.
use super::*;
use crate::rules::Template;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OLD: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/rules-baseline.txt"
);

fn policy(kind: &str) -> Option<Policy> {
    let rule = match kind {
        "personal" => Settings::template(Template::Personal),
        "prototyping" => Settings::template(Template::Prototyping),
        _ => return None,
    };
    Some(Policy {
        settings: rule,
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
        Ok(Allowed::Settings(_)) => "settings_allowed".into(),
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
                            changes: if changes == "clear" {
                                ChangeCheck::Clear
                            } else {
                                ChangeCheck::ProtectedPath
                            },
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

/// The stages a ticket goes through after `prepare`, as `rules::answer` gives them for the
/// project's settings. The saved lines come from the blueprint's routes as dispatch followed
/// them: design only for a visual change, review unless routing said it was not required
/// for a non-visual change, try-it for a visual change.
fn stage_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for (kind, template) in [
        ("production", Template::Production),
        ("personal", Template::Personal),
        ("prototyping", Template::Prototyping),
    ] {
        for visual in [false, true] {
            let ticket = Ticket {
                visual,
                ..Ticket::default()
            };
            let answer = rules::answer(&Settings::template(template), ticket, None);
            let stages: Vec<_> = [
                (Stage::Design, "design"),
                (Stage::Build, "build"),
                (Stage::Review, "review"),
                (Stage::TryIt, "try-it"),
                (Stage::Publish, "publish"),
            ]
            .into_iter()
            .filter(|(stage, _)| answer.applies(*stage))
            .map(|(_, name)| name)
            .collect();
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
