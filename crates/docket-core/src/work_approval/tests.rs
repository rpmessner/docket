use super::check;

const CHORE: &str = "## For you\nFaster builds\n## Why now\nSlow CI\n## Touches\nCache\n## Leaves alone\nTests\n## How to check\nRun twice\n## Risk or cost\nDisk\n## Visual change\nNo";

fn chore(body: &str, labels: &[&str]) -> crate::Ticket {
    let mut ticket = crate::parse(BADGE).expect("badge ticket");
    ticket.ticket_type = crate::TicketType::Chore;
    ticket.body = body.into();
    ticket.labels = labels.iter().map(ToString::to_string).collect();
    ticket
}

const SHORT: &str = "## For you\nFaster builds\n## How to check\nRun twice\n## Visual change\nNo";

#[test]
fn required_headings_by_type() {
    use crate::TicketType::{Bug, Chore, Decision, Epic, Feature, Task};
    let extra = &[
        "## Why now",
        "## Touches",
        "## Leaves alone",
        "## Risk or cost",
    ][..];
    for (kind, short_missing) in [
        (Bug, &[][..]),
        (Chore, &[]),
        (Feature, extra),
        (Task, extra),
        (Epic, extra),
        (Decision, extra),
    ] {
        for (body, missing) in [
            (SHORT, short_missing),
            (CHORE, &[][..]),
            (
                CHORE.trim_end_matches("## Visual change\nNo"),
                &["## Visual change"][..],
            ),
        ] {
            let mut ticket = chore(body, &[]);
            ticket.ticket_type = kind;
            let expected = if missing.is_empty() {
                vec![]
            } else {
                vec![super::Gap::Missing(missing.to_vec())]
            };
            assert_eq!(check(&ticket).gaps, expected, "{kind:?}: {body}");
        }
    }
}

#[test]
fn visual_by_label() {
    for (answer, plain, design) in [
        ("No", true, false),
        ("Yes", false, true),
        (
            "Specified\n> Move it left.\n> Keep the colour.",
            true,
            false,
        ),
        ("Specified", false, false),
        ("Specified\n>   ", false, false),
        ("Specified\n> <!-- hidden -->", false, false),
        ("Specified\n> Move it left.\nUnquoted", false, false),
        ("Specified\n```\n> Example\n```", false, false),
    ] {
        for (labels, valid) in [(&[][..], plain), (&["design"][..], design)] {
            let ticket = chore(&CHORE.replace("No", answer), labels);
            assert_eq!(check(&ticket).gaps.is_empty(), valid, "{answer} {labels:?}");
        }
    }
}

#[test]
fn refusal_rows() {
    for (from, to, labels, expected) in [
        ("No", "No", &[][..], ""),
        (
            "Cache\n## Leaves alone\nTests",
            "\n## Leaves alone\nTODO",
            &[],
            "Missing: ## Touches, ## Leaves alone.",
        ),
        (
            "Disk",
            "Disk\n## Why now\nAgain",
            &[],
            "Duplicate: ## Why now. Keep one answer.",
        ),
        (
            "## Touches\nCache\n## Leaves alone",
            "## Leaves alone\nCache\n## Touches",
            &[],
            "Out of order: ## Touches, ## Leaves alone. Use the order below.",
        ),
        (
            "No",
            "yes",
            &["design"],
            "Invalid ## Visual change. Write Yes, No or Specified followed by a quote.",
        ),
        (
            "No",
            "Yes",
            &["Design", "redesign"],
            "Add design to --labels. Keep the other labels.",
        ),
        (
            "No",
            "No",
            &["design"],
            "Visual change conflicts with design. Confirm scope with the coordinator before retrying.",
        ),
        ("No", "  Yes  ", &["other", "design"], ""),
        ("No", "Yes or No", &["design"], "Missing: ## Visual change."),
        (
            "No",
            "Maybe\n## Visual change\nNo",
            &[],
            "Duplicate: ## Visual change. Keep one answer.",
        ),
        ("Disk", "TBD", &[], "Missing: ## Risk or cost."),
    ] {
        let ticket = chore(&CHORE.replace(from, to), labels);
        let verdict = check(&ticket);
        let problem = super::incomplete(&ticket);
        assert_eq!(problem.is_none(), expected.is_empty());
        if let Some(problem) = problem {
            let reason = problem.owner_reason();
            assert!(
                !reason.contains("##") && reason.contains("coordinator"),
                "{reason}"
            );
            if expected.starts_with("Missing") {
                assert_eq!(
                    reason,
                    "This ticket was written before proposals were required. Its coordinator must complete the proposal before you can approve it."
                );
            }
        }
        assert_eq!(
            verdict
                .gaps
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" "),
            expected,
            "{to}"
        );
    }
}

#[test]
fn markdown_examples_are_not_answers() {
    for example in [
        "````md\n```\n## Touches\nCache\n````",
        "~~~\n## Touches\nCache\n~~~",
        "    ## Touches\n    Cache",
        "<!--\n## Touches\nCache\n-->",
        "> ## Touches\n> Cache",
        "## Touches\n> Cache",
        "## Touches\n<!-- Cache -->",
        "## Touches\n    Cache",
        "## Touches\n```\nCache\n```",
        "## Touches\nhttps://example.org/cache",
        "## Touches\n<https://example.org/cache>",
        "## Touches\n[https://example.org](https://example.org)",
        "## Touches\nWhere will behaviour change?",
        "## Touches\n# Other\nCache",
        "## Touches\n## Other\nCache",
        "## Touches\n   ",
        "- Example\n  ## Touches\n  Cache",
        "## Touches\nOther section\n===\nCache",
        "## Touches\nOther section\n---\nCache",
        "## Touches\n[link]: https://example.org",
        "## Touches\n[See here](https://example.org)",
        "## Touches\n- https://example.org",
    ] {
        let body = CHORE.replace("## Touches\nCache", example) + "\n## Notes\n## Touches\nCache";
        let mut ticket = chore(&body, &[]);
        ticket.ticket_type = crate::TicketType::Task;
        let verdict = check(&ticket);
        assert_eq!(
            verdict.gaps,
            [super::Gap::Missing(vec!["## Touches"])],
            "{example}"
        );
    }
}

#[test]
fn spec_proposals_keep_lists_and_paragraphs() {
    let spec = include_str!("../../../../docs/specs/work-approval.md");
    let examples: Vec<_> = spec
        .split("```markdown\n")
        .skip(1)
        .filter_map(|block| block.split_once("```").map(|(body, _)| body))
        .collect();
    assert_eq!(examples.len(), 4);
    for (body, design) in examples.into_iter().zip([true, false, false, true]) {
        let verdict = check(&chore(body, if design { &["design"] } else { &[] }));
        assert!(verdict.gaps.is_empty(), "{verdict:?}");
        assert_eq!(verdict.answers.len(), 7);
    }
    let list = "- Local\n- Remote\n\nOnly once";
    let verdict = check(&chore(&CHORE.replace("Cache", list), &[]));
    assert!(verdict.answers.contains(&("## Touches", list.into())));
}

#[test]
fn combined_gaps_follow_the_table() {
    let body = "## Why now\nNow\n## For you\nSpeed\n## How to check\nRun\n## Risk or cost\nDisk\n## How to check\nRun again\n## Visual change\nNo.";
    let mut ticket = chore(body, &[]);
    ticket.ticket_type = crate::TicketType::Task;
    let verdict = check(&ticket);
    assert_eq!(
        verdict
            .gaps
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "Missing: ## Touches, ## Leaves alone.",
            "Duplicate: ## How to check. Keep one answer.",
            "Out of order: ## For you, ## Why now. Use the order below.",
            "Invalid ## Visual change. Write Yes, No or Specified followed by a quote."
        ]
    );
    assert_eq!(
        verdict.answers.first(),
        Some(&("## For you", "Speed".into()))
    );
}

const BADGE: &str = include_str!("../../../../tickets/docket-av0.md");

#[test]
fn badge_proposal_lacks_every_answer() {
    let ticket = crate::parse(BADGE).expect("badge ticket");
    let before = crate::print(&ticket).expect("before");
    let verdict = check(&ticket);
    assert_eq!(crate::print(&ticket).expect("after"), before);
    assert_eq!(
        verdict
            .gaps
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "Missing: ## For you, ## Why now, ## Touches, ## Leaves alone, ## How to check, ## Risk or cost, ## Visual change."
        ]
    );
}
