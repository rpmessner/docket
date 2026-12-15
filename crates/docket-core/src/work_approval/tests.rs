use super::check;

const CHORE: &str = "## For you\nFaster builds\n## Why now\nSlow CI\n## Touches\nCache\n## Leaves alone\nTests\n## How to check\nRun twice\n## Risk or cost\nDisk\n## Visual change\nNo";

fn chore(body: &str, labels: &[&str]) -> crate::Ticket {
    let mut ticket = crate::parse(BADGE).expect("badge ticket");
    ticket.ticket_type = crate::TicketType::Chore;
    ticket.body = body.into();
    ticket.labels = labels.iter().map(ToString::to_string).collect();
    ticket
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
            "Invalid ## Visual change. Write Yes or No.",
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
        let verdict = check(&chore(&body, &[]));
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
    let verdict = check(&chore(body, &[]));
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
            "Invalid ## Visual change. Write Yes or No."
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
