use super::*;

#[test]
fn owner_approve_exception_applies_to_a_running_build_and_agent_review_is_stricter() {
    use crate::{
        rules::exception::{Actor, Choice, Exception},
        settings::Direction,
    };
    let copy = Settings::template(Template::Production);
    let mut current = Settings::template(Template::Prototyping);
    current.review = When::Risky;
    let exceptions = [
        Exception {
            choice: Choice::Review(When::Always),
            by: Actor::Agent,
            direction: Direction::Stricter,
        },
        Exception {
            choice: Choice::Approve(When::Never),
            by: Actor::Owner,
            direction: Direction::Looser,
        },
    ];
    let with = answer_with_exceptions(
        &copy.stricter(current),
        Ticket::default(),
        Some(&clear()),
        &exceptions,
    );
    assert_eq!(with.approval.without_owner, Some(Allowance::GateAndReview));
    let before_build = answer_with_exceptions(&current, Ticket::default(), None, &exceptions);
    assert!(before_build.applies(Stage::Review));
}

const VISUAL: Ticket = Ticket {
    kind: Kind::Other,
    visual: true,
    hard_to_undo: false,
    in_epic: true,
};
const PLAIN: Ticket = Ticket {
    kind: Kind::Other,
    visual: false,
    hard_to_undo: false,
    in_epic: true,
};

fn clear() -> Pull {
    Pull {
        one_way: Fact::Known(false),
        named_folders: Fact::Known(false),
        new_dependency: Fact::Known(false),
        size: Fact::Known(10),
        gate: Evidence::Met,
        review: Evidence::Met,
    }
}

fn base() -> Settings {
    Settings::template(Template::Production)
}

fn stages(answer: &Answer) -> Vec<Stage> {
    answer
        .stages
        .iter()
        .filter(|s| s.applies)
        .map(|s| s.stage)
        .collect()
}

fn optional(answer: &Answer) -> Vec<Stage> {
    stages(answer)
        .into_iter()
        .filter(|stage| {
            matches!(
                stage,
                Stage::Design | Stage::Review | Stage::TryIt | Stage::MergeApproval
            )
        })
        .collect()
}

#[test]
fn the_three_templates_are_todays_three_types() {
    // The factory table's rows: production, personal, prototyping.
    assert_eq!(
        Settings::template(Template::Production),
        Settings::from_factory_type(true, true)
    );
    assert_eq!(
        Settings::template(Template::Personal),
        Settings::from_factory_type(false, true)
    );
    assert_eq!(
        Settings::template(Template::Prototyping),
        Settings::from_factory_type(false, false)
    );
    let production = Settings::template(Template::Production);
    assert_eq!(production.go, GoScope::Epics);
    assert_eq!(production.design_pick, DesignPick::Owner);
    assert_eq!(
        (production.approve, production.try_it),
        (When::Always, When::Always)
    );
    let personal = Settings::template(Template::Personal);
    assert_eq!(
        (personal.approve, personal.review),
        (When::Never, When::Always)
    );
    let prototyping = Settings::template(Template::Prototyping);
    assert_eq!(
        (prototyping.approve, prototyping.review),
        (When::Never, When::Never)
    );
}

/// Stage and approval answers for the three templates: (template, ticket, pull, stages that
/// are switchable and apply, owner needed).
#[test]
fn templates_give_todays_answers() {
    use Stage::{Design, MergeApproval, Review, TryIt};
    type Case = (Template, Ticket, Option<Pull>, &'static [Stage], bool);
    let cases: [Case; 8] = [
        (
            Template::Production,
            PLAIN,
            None,
            &[Review, MergeApproval],
            true,
        ),
        (
            Template::Production,
            VISUAL,
            None,
            &[Design, Review, TryIt, MergeApproval],
            true,
        ),
        (Template::Personal, PLAIN, None, &[Review], false),
        (
            Template::Personal,
            VISUAL,
            None,
            &[Design, Review, TryIt],
            false,
        ),
        (Template::Prototyping, PLAIN, None, &[], false),
        (
            Template::Prototyping,
            VISUAL,
            None,
            &[Design, Review, TryIt],
            false,
        ),
        // One-way and protected folders still need Approve under Personal and Prototyping.
        (
            Template::Personal,
            PLAIN,
            Some(Pull {
                one_way: Fact::Known(true),
                ..clear()
            }),
            &[Review, MergeApproval],
            true,
        ),
        (
            Template::Prototyping,
            PLAIN,
            Some(Pull {
                named_folders: Fact::Known(true),
                ..clear()
            }),
            &[MergeApproval],
            true,
        ),
    ];
    for (template, ticket, pull, expected, owner) in cases {
        let answer = answer(&Settings::template(template), ticket, pull.as_ref());
        assert_eq!(
            optional(&answer),
            expected,
            "{template:?} {ticket:?} {pull:?}"
        );
        assert_eq!(answer.approval.owner_needed, owner, "{template:?} {pull:?}");
    }
}

#[test]
fn approve_always_needs_the_owner_and_says_why() {
    let answer = answer(&base(), PLAIN, Some(&clear()));
    assert!(answer.approval.owner_needed);
    assert_eq!(answer.approval.without_owner, None);
    assert_eq!(
        answer.approval.because,
        [Why {
            setting: Setting::Approve,
            value: "always",
            risks: vec![],
            ticket_exception: None,
        }]
    );
}

#[test]
fn approve_never_merges_on_the_gate_and_the_review() {
    for (template, allowance) in [
        (Template::Personal, Allowance::GateAndReview),
        (Template::Prototyping, Allowance::GateOnly),
    ] {
        let settings = Settings::template(template);
        let ok = answer(&settings, PLAIN, Some(&clear()));
        assert_eq!(ok.approval.without_owner, Some(allowance));
        let no_gate = Pull {
            gate: Evidence::Unmet,
            ..clear()
        };
        assert_eq!(
            answer(&settings, PLAIN, Some(&no_gate))
                .approval
                .without_owner,
            None
        );
        let unreadable = Pull {
            gate: Evidence::Unreadable,
            ..clear()
        };
        assert_eq!(
            answer(&settings, PLAIN, Some(&unreadable))
                .approval
                .without_owner,
            None
        );
        let nothing = answer(&settings, PLAIN, None);
        assert_eq!(nothing.approval.without_owner, None);
        assert!(
            !nothing.approval.owner_needed,
            "a fact not there yet is not a match"
        );
    }
    let no_review = Pull {
        review: Evidence::Unmet,
        ..clear()
    };
    let personal = Settings::template(Template::Personal);
    assert_eq!(
        answer(&personal, PLAIN, Some(&no_review))
            .approval
            .without_owner,
        None
    );
    let prototyping = Settings::template(Template::Prototyping);
    assert_eq!(
        answer(&prototyping, PLAIN, Some(&no_review))
            .approval
            .without_owner,
        Some(Allowance::GateOnly)
    );
}

#[test]
fn approve_never_still_needs_the_owner_for_one_way_and_protected_folders() {
    let settings = Settings::template(Template::Personal);
    for pull in [
        Pull {
            one_way: Fact::Known(true),
            ..clear()
        },
        Pull {
            named_folders: Fact::Known(true),
            ..clear()
        },
        Pull {
            named_folders: Fact::Unreadable,
            ..clear()
        },
        Pull {
            one_way: Fact::Unreadable,
            ..clear()
        },
    ] {
        let answer = answer(&settings, PLAIN, Some(&pull));
        assert!(answer.approval.owner_needed, "{pull:?}");
        assert_eq!(answer.approval.because[0].setting, Setting::ProtectedAlways);
    }
    // A dependency or a size is not one of them.
    let pull = Pull {
        new_dependency: Fact::Known(true),
        size: Fact::Known(99_999),
        ..clear()
    };
    assert!(!answer(&settings, PLAIN, Some(&pull)).approval.owner_needed);
}

#[test]
fn approve_risky_asks_only_when_a_ticked_risk_matches() {
    let settings = Settings {
        approve: When::Risky,
        ..base()
    };
    assert!(
        !answer(&settings, PLAIN, Some(&clear()))
            .approval
            .owner_needed
    );
    let cases = [
        (
            Ticket {
                hard_to_undo: true,
                ..PLAIN
            },
            clear(),
            Risk::HardToUndo,
        ),
        (VISUAL, clear(), Risk::Visual),
        (
            PLAIN,
            Pull {
                one_way: Fact::Known(true),
                ..clear()
            },
            Risk::HardToUndo,
        ),
        (
            PLAIN,
            Pull {
                named_folders: Fact::Known(true),
                ..clear()
            },
            Risk::NamedFolders,
        ),
        (
            PLAIN,
            Pull {
                new_dependency: Fact::Known(true),
                ..clear()
            },
            Risk::NewDependency,
        ),
    ];
    for (ticket, pull, risk) in cases {
        let answer = answer(&settings, ticket, Some(&pull));
        assert!(answer.approval.owner_needed, "{risk:?}");
        assert!(
            answer.approval.because[0]
                .risks
                .iter()
                .any(|c| c.risk == risk),
            "{risk:?}"
        );
    }
}

#[test]
fn an_unticked_risk_does_not_count() {
    let none = Checklist {
        ticked: Ticks::NONE,
        size_over: None,
    };
    let settings = Settings {
        approve: When::Risky,
        checklist: none,
        ..base()
    };
    let pull = Pull {
        named_folders: Fact::Known(true),
        new_dependency: Fact::Known(true),
        size: Fact::Known(1_000_000),
        ..clear()
    };
    assert!(!answer(&settings, VISUAL, Some(&pull)).approval.owner_needed);
}

#[test]
fn size_counts_only_above_its_limit() {
    let checklist = Checklist {
        ticked: Settings::CHECKLIST.ticked.with(Risk::Size),
        size_over: Some(100),
    };
    // Unticked, the same size means nothing.
    let unticked = Settings {
        approve: When::Risky,
        checklist: Checklist {
            ticked: Settings::CHECKLIST.ticked,
            size_over: Some(100),
        },
        ..base()
    };
    let big = Pull {
        size: Fact::Known(10_000),
        ..clear()
    };
    assert!(!answer(&unticked, PLAIN, Some(&big)).approval.owner_needed);
    let settings = Settings {
        approve: When::Risky,
        checklist,
        ..base()
    };
    for (lines, owner) in [(100, false), (101, true)] {
        let pull = Pull {
            size: Fact::Known(lines),
            ..clear()
        };
        assert_eq!(
            answer(&settings, PLAIN, Some(&pull)).approval.owner_needed,
            owner,
            "{lines}"
        );
    }
    let unreadable = Pull {
        size: Fact::Unreadable,
        ..clear()
    };
    assert!(
        answer(&settings, PLAIN, Some(&unreadable))
            .approval
            .owner_needed
    );
}

#[test]
fn a_file_that_cannot_be_read_counts_as_a_match() {
    let settings = Settings {
        approve: When::Risky,
        ..base()
    };
    for pull in [
        Pull {
            named_folders: Fact::Unreadable,
            ..clear()
        },
        Pull {
            new_dependency: Fact::Unreadable,
            ..clear()
        },
        Pull {
            one_way: Fact::Unreadable,
            ..clear()
        },
    ] {
        let answer = answer(&settings, PLAIN, Some(&pull));
        assert!(answer.approval.owner_needed, "{pull:?}");
        assert!(
            answer.approval.because[0]
                .risks
                .iter()
                .all(|c| c.hit == Hit::Unreadable)
        );
    }
}

#[test]
fn a_fact_that_does_not_exist_yet_is_not_unreadable() {
    let settings = Settings {
        approve: When::Risky,
        review: When::Risky,
        ..base()
    };
    // Design sees the ticket only: no pull facts, and no match for them.
    let design = answer(&settings, VISUAL, None);
    assert!(design.applies(Stage::Design));
    // Before any build exists, nothing about the changes is known.
    let early = answer(&settings, PLAIN, None);
    assert!(!early.applies(Stage::Review));
    assert!(!early.approval.owner_needed);
    // The default of every fact is "not yet".
    assert_eq!(Pull::default().named_folders, Fact::NotYet);
    // The same fact, unreadable, does match.
    let unreadable = Pull {
        named_folders: Fact::Unreadable,
        ..Pull::default()
    };
    assert!(
        answer(&settings, PLAIN, Some(&unreadable))
            .approval
            .owner_needed
    );
    assert!(answer(&settings, PLAIN, Some(&unreadable)).applies(Stage::Review));
}

#[test]
fn design_uses_the_ticket_only() {
    let settings = Settings {
        design: When::Risky,
        ..base()
    };
    let one_way = Pull {
        one_way: Fact::Known(true),
        ..clear()
    };
    // The pull's one-way mark is not visible at design; the ticket's own is.
    assert!(answer(&settings, VISUAL, Some(&one_way)).applies(Stage::Design));
    let risky_only = Checklist {
        ticked: Settings::CHECKLIST.ticked.without(Risk::Visual),
        ..Settings::CHECKLIST
    };
    let settings = Settings {
        design: When::Risky,
        checklist: risky_only,
        ..base()
    };
    assert!(!answer(&settings, VISUAL, Some(&one_way)).applies(Stage::Design));
    let hard = Ticket {
        hard_to_undo: true,
        ..VISUAL
    };
    assert!(answer(&settings, hard, None).applies(Stage::Design));
}

#[test]
fn design_and_try_it_apply_to_visual_changes_only() {
    let answer = answer(&base(), PLAIN, Some(&clear()));
    for stage in [Stage::Design, Stage::TryIt] {
        let one = answer.stages.iter().find(|s| s.stage == stage).unwrap();
        assert!(!one.applies);
        assert_eq!(one.why.value, "visual only");
    }
    assert_eq!(answer.design_pick, None);
}

#[test]
fn design_pick_is_reported_when_design_applies() {
    for pick in [DesignPick::Owner, DesignPick::Agent] {
        let settings = Settings {
            design_pick: pick,
            ..base()
        };
        assert_eq!(answer(&settings, VISUAL, None).design_pick, Some(pick));
    }
    let off = Settings {
        design: When::Never,
        ..base()
    };
    assert_eq!(answer(&off, VISUAL, None).design_pick, None);
}

#[test]
fn review_for_a_visual_change_has_its_own_switch() {
    let off = Settings {
        review: When::Never,
        ..base()
    };
    let visual = answer(&off, VISUAL, None);
    assert!(visual.applies(Stage::Review), "stays on");
    assert_eq!(
        visual
            .stages
            .iter()
            .find(|s| s.stage == Stage::Review)
            .unwrap()
            .why
            .setting,
        Setting::VisualReview
    );
    assert!(!answer(&off, PLAIN, None).applies(Stage::Review));
    let skip = Settings {
        visual_skips_review: true,
        ..off
    };
    assert!(!answer(&skip, VISUAL, None).applies(Stage::Review));
    let on = Settings {
        visual_skips_review: true,
        ..base()
    };
    assert!(answer(&on, VISUAL, None).applies(Stage::Review));
}

#[test]
fn review_and_try_it_can_be_limited_to_risky_changes() {
    let settings = Settings {
        review: When::Risky,
        try_it: When::Risky,
        ..base()
    };
    let plain = answer(&settings, PLAIN, Some(&clear()));
    assert!(!plain.applies(Stage::Review));
    let risky = Pull {
        new_dependency: Fact::Known(true),
        ..clear()
    };
    assert!(answer(&settings, PLAIN, Some(&risky)).applies(Stage::Review));
    let checklist = Checklist {
        ticked: Settings::CHECKLIST.ticked.without(Risk::Visual),
        ..Settings::CHECKLIST
    };
    let settings = Settings {
        review: When::Always,
        try_it: When::Risky,
        checklist,
        ..base()
    };
    assert!(!answer(&settings, VISUAL, Some(&clear())).applies(Stage::TryIt));
    assert!(answer(&settings, VISUAL, Some(&risky)).applies(Stage::TryIt));
    let never = Settings {
        try_it: When::Never,
        ..base()
    };
    assert!(!answer(&never, VISUAL, None).applies(Stage::TryIt));
}

#[test]
fn install_serializes_after_integrate_and_uses_post_merge_risks() {
    let changed = Pull {
        new_dependency: Fact::Known(true),
        ..clear()
    };
    for (when, pull, applies, value, hits) in [
        (When::Never, None, false, "never", &[][..]),
        (When::Risky, Some(&clear()), false, "risky", &[]),
        (
            When::Risky,
            Some(&changed),
            true,
            "risky",
            &[("new_dependency", "matched")],
        ),
        (
            When::Risky,
            None,
            true,
            "risky",
            &[
                ("hard_to_undo", "unreadable"),
                ("named_folders", "unreadable"),
                ("new_dependency", "unreadable"),
            ],
        ),
        (When::Always, None, true, "always", &[]),
    ] {
        let settings = Settings {
            install: when,
            ..base()
        };
        let json = serde_json::to_value(answer(&settings, PLAIN, pull)).unwrap();
        let mut after_integrate = json["stages"]
            .as_array()
            .unwrap()
            .iter()
            .skip_while(|row| row["stage"] != "integrate")
            .skip(1);
        let row = after_integrate.next().unwrap();
        assert_eq!(row["stage"], "install");
        assert_eq!(row["applies"], applies);
        assert_eq!(row["why"]["setting"], "install");
        assert_eq!(row["why"]["value"], value);
        let risks: Vec<_> = row["why"]["risks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| (hit["risk"].as_str().unwrap(), hit["hit"].as_str().unwrap()))
            .collect();
        assert_eq!(risks, hits);
        assert_eq!(after_integrate.next().unwrap()["stage"], "close-out");
    }
}

#[test]
fn missing_pull_facts_only_count_for_checked_install_risks() {
    let settings = Settings {
        install: When::Risky,
        try_it: When::Risky,
        checklist: Checklist {
            ticked: Ticks::NONE.with(Risk::Size),
            size_over: Some(20),
        },
        ..base()
    };
    let unknown = answer(&settings, VISUAL, Some(&Pull::default()));
    assert!(unknown.applies(Stage::Install));
    assert!(!unknown.applies(Stage::TryIt));
    assert!(!answer(&settings, VISUAL, Some(&clear())).applies(Stage::Install));

    let ticket_only = Settings {
        checklist: Checklist {
            ticked: Ticks::NONE.with(Risk::Visual),
            size_over: None,
        },
        ..settings
    };
    assert!(answer(&ticket_only, VISUAL, None).applies(Stage::Install));
    assert!(!answer(&ticket_only, PLAIN, None).applies(Stage::Install));
}

#[test]
fn the_fixed_stages_always_run() {
    let off = Settings {
        design: When::Never,
        review: When::Never,
        try_it: When::Never,
        approve: When::Never,
        ..base()
    };
    for ticket in [PLAIN, VISUAL] {
        let answer = answer(&off, ticket, None);
        for stage in [
            Stage::Select,
            Stage::Prepare,
            Stage::Build,
            Stage::Publish,
            Stage::Integrate,
            Stage::CloseOut,
        ] {
            assert!(answer.applies(stage), "{stage:?}");
        }
    }
}

#[test]
fn the_strictest_rule_wins() {
    // Approve never, but the change is one-way: the owner is needed, and says which rule.
    let settings = Settings::template(Template::Prototyping);
    let pull = Pull {
        one_way: Fact::Known(true),
        named_folders: Fact::Known(true),
        ..clear()
    };
    let answer = answer(&settings, PLAIN, Some(&pull));
    assert!(answer.approval.owner_needed);
    assert!(answer.applies(Stage::MergeApproval));
    assert_eq!(answer.approval.without_owner, None);
}

#[test]
fn go_follows_its_scope() {
    let go = |scope, ticket| {
        answer(
            &Settings {
                go: scope,
                ..base()
            },
            ticket,
            None,
        )
        .start
    };
    let bug = Ticket {
        kind: Kind::Bug,
        ..PLAIN
    };
    let chore = Ticket {
        kind: Kind::Chore,
        in_epic: false,
        ..PLAIN
    };
    let visual_bug = Ticket {
        kind: Kind::Bug,
        ..VISUAL
    };
    assert_eq!(go(GoScope::EveryTicket, bug), Start::OwnMark);
    assert_eq!(go(GoScope::Epics, bug), Start::EpicMark);
    assert_eq!(
        go(
            GoScope::Epics,
            Ticket {
                in_epic: false,
                ..bug
            }
        ),
        Start::OwnMark
    );
    assert_eq!(go(GoScope::BugsAndChores, bug), Start::Alone);
    assert_eq!(go(GoScope::BugsAndChores, chore), Start::Alone);
    assert_eq!(go(GoScope::BugsAndChores, visual_bug), Start::EpicMark);
    assert_eq!(go(GoScope::BugsAndChores, PLAIN), Start::EpicMark);
}

#[test]
fn the_answer_serializes_as_data() {
    let answer = answer(&base(), PLAIN, Some(&clear()));
    let json = serde_json::to_value(&answer).unwrap();
    assert_eq!(json["start"], "epic_mark");
    assert_eq!(json["approval"]["owner_needed"], true);
    assert_eq!(json["stages"][4]["stage"], "review");
    assert_eq!(json["stages"][4]["why"]["setting"], "review");
}

mod stricter {
    use super::*;
    use proptest::prelude::*;

    fn when() -> impl Strategy<Value = When> {
        prop_oneof![Just(When::Always), Just(When::Risky), Just(When::Never)]
    }

    fn fact() -> impl Strategy<Value = Fact> {
        prop_oneof![
            Just(Fact::NotYet),
            Just(Fact::Unreadable),
            any::<bool>().prop_map(Fact::Known)
        ]
    }

    fn evidence() -> impl Strategy<Value = Evidence> {
        prop_oneof![
            Just(Evidence::NotYet),
            Just(Evidence::Met),
            Just(Evidence::Unmet),
            Just(Evidence::Unreadable)
        ]
    }

    fn settings() -> impl Strategy<Value = Settings> {
        (
            (when(), when(), when(), any::<bool>(), 0u8..32),
            prop::option::of(0u64..100),
        )
            .prop_map(|((approve, review, try_it, skips, ticks), size_over)| {
                let mut ticked = Ticks::NONE;
                for (bit, risk) in [
                    Risk::Visual,
                    Risk::HardToUndo,
                    Risk::NamedFolders,
                    Risk::NewDependency,
                    Risk::Size,
                ]
                .into_iter()
                .enumerate()
                {
                    if ticks & (1 << bit) != 0 {
                        ticked = ticked.with(risk);
                    }
                }
                Settings {
                    approve,
                    review,
                    try_it,
                    visual_skips_review: skips,
                    checklist: Checklist { ticked, size_over },
                    ..base()
                }
            })
    }

    fn pull() -> impl Strategy<Value = Pull> {
        (
            (fact(), fact(), fact()),
            prop_oneof![
                Just(Fact::NotYet),
                Just(Fact::Unreadable),
                (0u64..200).prop_map(Fact::Known)
            ],
            (evidence(), evidence()),
        )
            .prop_map(
                |((one_way, named_folders, new_dependency), size, (gate, review))| Pull {
                    one_way,
                    named_folders,
                    new_dependency,
                    size,
                    gate,
                    review,
                },
            )
    }

    fn ticket() -> impl Strategy<Value = Ticket> {
        (any::<bool>(), any::<bool>()).prop_map(|(visual, hard_to_undo)| Ticket {
            visual,
            hard_to_undo,
            ..PLAIN
        })
    }

    proptest! {
        #[test]
        fn never_allows_what_either_refuses(
            a in settings(), b in settings(), ticket in ticket(), pull in pull()
        ) {
            let combined = a.stricter(b);
            let (left, right) = (
                answer(&a, ticket, Some(&pull)).approval,
                answer(&b, ticket, Some(&pull)).approval,
            );
            let both = answer(&combined, ticket, Some(&pull)).approval;
            if left.owner_needed || right.owner_needed {
                prop_assert!(both.owner_needed);
            }
            if both.without_owner.is_some() {
                prop_assert!(left.without_owner.is_some() && right.without_owner.is_some());
            }
            if let Some(allowance) = both.without_owner {
                // Never a lighter proof than either side asks for.
                if left.review_needed || right.review_needed {
                    prop_assert_eq!(allowance, Allowance::GateAndReview);
                }
            }
        }

        #[test]
        fn is_order_free_and_idempotent(a in settings(), b in settings()) {
            prop_assert_eq!(a.stricter(b), b.stricter(a));
            prop_assert_eq!(a.stricter(a), a);
        }
    }

    #[test]
    fn lists_combine_so_every_tick_and_the_smaller_size_limit_apply() {
        let left = Settings {
            checklist: Checklist {
                ticked: Ticks::NONE.with(Risk::Visual).with(Risk::Size),
                size_over: Some(300),
            },
            ..base()
        };
        let right = Settings {
            checklist: Checklist {
                ticked: Ticks::NONE.with(Risk::NewDependency),
                size_over: Some(100),
            },
            ..base()
        };
        let both = left.stricter(right).checklist;
        for risk in [Risk::Visual, Risk::NewDependency, Risk::Size] {
            assert!(both.ticked.has(risk), "{risk:?}");
        }
        assert!(!both.ticked.has(Risk::NamedFolders));
        assert_eq!(both.size_over, Some(100));
        // A limit on one side only still applies.
        let none = Settings {
            checklist: Checklist {
                ticked: Ticks::NONE,
                size_over: None,
            },
            ..base()
        };
        assert_eq!(left.stricter(none).checklist.size_over, Some(300));
    }

    #[test]
    fn the_looser_approve_loses() {
        let risky = Settings {
            approve: When::Risky,
            ..base()
        };
        let never = Settings {
            approve: When::Never,
            ..base()
        };
        assert_eq!(never.stricter(risky).approve, When::Risky);
        assert_eq!(never.stricter(base()).approve, When::Always);
        assert_eq!(never.stricter(never).approve, When::Never);
    }
}
