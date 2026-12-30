use super::*;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).expect("test instant")
}

const fn build(turn: Turn, check: Option<Check>) -> Herdr {
    Herdr::Fresh(Some(Build { turn, check }))
}

const WAIT: Wait<'_> = Wait {
    explanation: "Pick a layout",
    cause: Cause::Question { id: "demo-q-a" },
    since: None,
};
const BLOCKER: Wait<'_> = Wait {
    explanation: "Waiting for demo-2",
    cause: Cause::Ticket { id: "demo-2" },
    since: None,
};

fn ready() -> Facts<'static> {
    Facts {
        approved: true,
        herdr: Herdr::Fresh(None),
        ..Facts::default()
    }
}

fn assert_rows(rows: &[(&str, Facts<'_>, Option<State>, Option<&str>)]) {
    for (row, facts, state, reason) in rows {
        let answer = decide(facts, at(3000));
        assert_eq!((answer.state, answer.reason), (*state, *reason), "{row}");
    }
}

#[test]
fn closed_backlog_unreadable_working_and_wait_precedence() {
    let ready = ready();
    assert_rows(&[
        (
            "1 closed, regardless of unreadable records",
            Facts {
                ticket: TicketRecord::Closed {
                    day: Some("2026-12-26"),
                },
                unreadable: Some(Unreadable::Hold),
                ..ready
            },
            Some(State::Done),
            Some("2026-12-26"),
        ),
        (
            "2 before 3",
            Facts {
                ticket: TicketRecord::Backlog,
                unreadable: Some(Unreadable::Hold),
                ..ready
            },
            None,
            None,
        ),
        (
            "3 before 4",
            Facts {
                unreadable: Some(Unreadable::Question),
                herdr: build(Turn::Working, None),
                ..ready
            },
            Some(State::Blocked),
            Some("Its question can't be read"),
        ),
        (
            "3 hold",
            Facts {
                unreadable: Some(Unreadable::Hold),
                ..ready
            },
            Some(State::Blocked),
            Some("Its hold can't be read"),
        ),
        (
            "4 before 5",
            Facts {
                herdr: build(Turn::Working, None),
                wait: Some(WAIT),
                ..ready
            },
            Some(State::Building),
            Some("Building"),
        ),
        (
            "4 yields to 6",
            Facts {
                herdr: build(Turn::Working, Some(Check::Running(at(100)))),
                ..ready
            },
            Some(State::Stuck),
            Some("Check running for over 45 minutes"),
        ),
        (
            "5 before 6",
            Facts {
                wait: Some(WAIT),
                herdr: build(Turn::Failed, None),
                ..ready
            },
            Some(State::Blocked),
            Some("Pick a layout"),
        ),
    ]);
}

#[test]
fn failures_and_handoff_precedence() {
    let ready = ready();
    assert_rows(&[
        (
            "6 before 12",
            Facts {
                herdr: build(Turn::Failed, None),
                report_at: Some(at(100)),
                ..ready
            },
            Some(State::Stuck),
            Some("Build failed"),
        ),
        (
            "6 death",
            Facts {
                herdr: build(Turn::Died, None),
                ..ready
            },
            Some(State::Stuck),
            Some("Build died"),
        ),
        (
            "6 prompt",
            Facts {
                herdr: build(Turn::Prompt, None),
                ..ready
            },
            Some(State::Stuck),
            Some("Build stopped at a prompt"),
        ),
        (
            "6 usage",
            Facts {
                herdr: build(Turn::UsageLimit, None),
                ..ready
            },
            Some(State::Stuck),
            Some("Usage limit reached"),
        ),
        (
            "6 waiting check",
            Facts {
                herdr: build(Turn::Working, Some(Check::Waiting(at(100)))),
                ..ready
            },
            Some(State::Stuck),
            Some("Check waiting for over 45 minutes"),
        ),
        (
            "12 ended",
            Facts {
                herdr: build(Turn::Ended, None),
                ..ready
            },
            Some(State::FinishingUp),
            Some("Finished, waiting for review"),
        ),
        (
            "13 owns ended build once review starts",
            Facts {
                stage: Some(Stage::Review),
                herdr: build(Turn::Ended, None),
                report_at: Some(at(100)),
                approved: false,
                ..ready
            },
            Some(State::FinishingUp),
            Some("In review"),
        ),
        (
            "13 merge then close",
            Facts {
                stage: Some(Stage::End),
                ..ready
            },
            Some(State::FinishingUp),
            Some("Build loop ended"),
        ),
    ]);
}

#[test]
fn pulls_take_precedence_in_table_order() {
    let ready = ready();
    let approved = Pull::Ready {
        clock: MergeClock::Owner(at(2000)),
        conflict: false,
    };
    let merge_blocked = Pull::Blocked { ticket: "demo-2" };
    for (name, facts, expected) in [
        (
            "4 before owner wait",
            Facts {
                herdr: build(Turn::Working, None),
                pull: Pull::Waiting {
                    url: "https://github.com/example/demo/pull/1",
                },
                ..ready
            },
            (State::Building, "Building"),
        ),
        (
            "5 before 6 when approval no longer covers the head",
            Facts {
                herdr: build(Turn::Failed, None),
                pull: Pull::Waiting {
                    url: "https://github.com/example/demo/pull/1",
                },
                ..ready
            },
            (State::Blocked, "Review the pull request"),
        ),
        (
            "unrelated recorded wait still wins",
            Facts {
                pull: approved,
                wait: Some(WAIT),
                ..ready
            },
            (State::Blocked, "Pick a layout"),
        ),
        (
            "6 before 7",
            Facts {
                pull: merge_blocked,
                herdr: build(Turn::Failed, None),
                ..ready
            },
            (State::Stuck, "Build failed"),
        ),
        (
            "7 approved but blocked even with a slot",
            Facts {
                pull: merge_blocked,
                slot: Slot::Granted { at: Some(at(2500)) },
                ..ready
            },
            (State::Blocked, "Waiting for another ticket to merge"),
        ),
        (
            "8 before 9",
            Facts {
                pull: approved,
                slot: Slot::Granted { at: Some(at(2500)) },
                ..ready
            },
            (State::FinishingUp, "Approved"),
        ),
        (
            "4 before 8 when actively changing code",
            Facts {
                herdr: build(Turn::Working, None),
                stage: Some(Stage::Fix),
                pull: approved,
                ..ready
            },
            (State::Building, "Fixing"),
        ),
    ] {
        let answer = decide(&facts, at(3000));
        assert_eq!(
            (answer.state, answer.reason),
            (Some(expected.0), Some(expected.1)),
            "{name}"
        );
    }
}

#[test]
fn names_the_owner_ask_or_the_ticket_that_must_merge_first() {
    let url = "https://github.com/example/demo/pull/1";
    let ticket = "demo-2";
    for (pull, cause) in [
        (Pull::Waiting { url }, Cause::Pull { url }),
        (Pull::Blocked { ticket }, Cause::Ticket { id: ticket }),
    ] {
        assert_eq!(
            decide(&Facts { pull, ..ready() }, at(3000)).cause,
            Some(cause)
        );
    }
}

#[test]
fn merge_clock_uses_approval_or_opening_not_ongoing_tests() {
    for (clock, reason) in [
        (MergeClock::Owner(at(2000)), "Approved"),
        (MergeClock::Exempt(Some(at(2000))), "Ready to merge"),
    ] {
        let facts = Facts {
            pull: Pull::Ready {
                clock,
                conflict: false,
            },
            stage: Some(Stage::Integrate),
            herdr: build(Turn::Working, None),
            pending_gate_at: Some(at(9_000)),
            ..ready()
        };
        let before = decide(&facts, at(9199));
        assert_eq!(before.state, Some(State::FinishingUp));
        let at_limit = decide(&facts, at(9200));
        assert_eq!(at_limit.state, Some(State::Stuck));
        assert_eq!(at_limit.reason, Some(reason));
        assert_eq!(at_limit.started_at, Some(at(2000)));
    }
    let unknown_clock = Facts {
        pull: Pull::Ready {
            clock: MergeClock::Exempt(None),
            conflict: true,
        },
        ..ready()
    };
    let answer = decide(&unknown_clock, at(90000));
    assert_eq!(answer.state, Some(State::FinishingUp));
    assert_eq!(answer.started_at, None);
}

#[test]
fn grants_and_waits_take_precedence_over_an_ended_build() {
    let ready = ready();
    let waiting = Slot::Queued {
        place: 3,
        continues: true,
    };
    let lapsed = Slot::Lapsed { at: at(2500) };
    let ended = Facts {
        herdr: build(Turn::Ended, None),
        ..ready
    };
    assert_rows(&[
        (
            "9 granted",
            Facts {
                slot: Slot::Granted { at: Some(at(2600)) },
                ..ended
            },
            Some(State::OnDeck),
            Some("Starting"),
        ),
        (
            "10 lapsed",
            Facts {
                slot: lapsed,
                ..ended
            },
            Some(State::Stuck),
            Some("Got a slot but didn't start"),
        ),
        (
            "11 before 12",
            Facts {
                slot: waiting,
                ..ended
            },
            Some(State::OnDeck),
            Some("Continues a build"),
        ),
        (
            "5 before 9",
            Facts {
                slot: Slot::Granted { at: None },
                wait: Some(WAIT),
                ..ended
            },
            Some(State::Blocked),
            Some("Pick a layout"),
        ),
        (
            "11 new work",
            Facts {
                slot: Slot::Queued {
                    place: 1,
                    continues: false,
                },
                ..ready
            },
            Some(State::OnDeck),
            Some("Waiting for a slot"),
        ),
    ]);
}

#[test]
fn approval_dependencies_and_claim_precedence() {
    let ready = ready();
    assert_rows(&[
        (
            "14 before 15",
            Facts {
                approved: false,
                planning: true,
                ..ready
            },
            Some(State::NeedsApproval),
            None,
        ),
        (
            "16 before 15 when something else blocks",
            Facts {
                planning: true,
                blocker: Some(BLOCKER),
                ..ready
            },
            Some(State::Blocked),
            Some("Waiting for demo-2"),
        ),
        (
            "15 planning",
            Facts {
                planning: true,
                ..ready
            },
            Some(State::Blocked),
            Some("Planning you're doing in chat"),
        ),
        (
            "16 before 17",
            Facts {
                blocker: Some(BLOCKER),
                ticket: TicketRecord::Claimed { at: None },
                ..ready
            },
            Some(State::Blocked),
            Some("Waiting for demo-2"),
        ),
        (
            "17 before 18",
            Facts {
                ticket: TicketRecord::Claimed { at: None },
                ..ready
            },
            Some(State::OnDeck),
            Some("Starting"),
        ),
        (
            "18 fallback",
            ready,
            Some(State::OnDeck),
            Some("Not in line yet"),
        ),
    ]);
}

#[test]
fn passes_through_saved_cause_stage_time_and_round() {
    let ready = ready();
    assert_eq!(
        decide(
            &Facts {
                wait: Some(WAIT),
                ..ready
            },
            at(3000)
        )
        .cause,
        Some(WAIT.cause)
    );
    assert_eq!(
        decide(
            &Facts {
                blocker: Some(BLOCKER),
                ..ready
            },
            at(3000)
        )
        .cause,
        Some(BLOCKER.cause)
    );
    let staged = Facts {
        herdr: build(Turn::Working, None),
        stage: Some(Stage::Fix),
        stage_at: Some(at(900)),
        round: Some(3),
        ..ready
    };
    let answer = decide(&staged, at(3000));
    assert_eq!(
        (answer.state, answer.started_at, answer.round),
        (Some(State::Building), Some(at(900)), Some(3))
    );
}

#[test]
fn saved_clocks_and_missing_times() {
    let ready = Facts {
        approved: true,
        herdr: Herdr::Fresh(None),
        ..Facts::default()
    };
    for (facts, limit, healthy, stuck) in [
        (
            Facts {
                report_at: Some(at(100)),
                released_at: Some(at(200)),
                ..ready
            },
            1800,
            State::FinishingUp,
            "Finished, waiting for review",
        ),
        (
            Facts {
                report_at: Some(at(200)),
                released_at: Some(at(100)),
                ..ready
            },
            1800,
            State::FinishingUp,
            "Finished, waiting for review",
        ),
        (
            Facts {
                stage: Some(Stage::Review),
                stage_at: Some(at(50)),
                last_activity_at: Some(at(100)),
                ..ready
            },
            7200,
            State::FinishingUp,
            "In review",
        ),
        (
            Facts {
                ticket: TicketRecord::Claimed { at: Some(at(100)) },
                ..ready
            },
            1800,
            State::OnDeck,
            "Claimed, nothing running",
        ),
    ] {
        assert_eq!(decide(&facts, at(99 + limit)).state, Some(healthy));
        let answer = decide(&facts, at(100 + limit));
        assert_eq!(
            (answer.state, answer.started_at, answer.reason),
            (Some(State::Stuck), Some(at(100)), Some(stuck))
        );
    }
    for facts in [
        Facts {
            stage: Some(Stage::Review),
            ..ready
        },
        Facts {
            herdr: build(Turn::Ended, None),
            ..ready
        },
        Facts {
            ticket: TicketRecord::Claimed { at: None },
            ..ready
        },
    ] {
        let answer = decide(&facts, at(100_000));
        assert_ne!(answer.state, Some(State::Stuck));
        assert_eq!(answer.started_at, None);
    }
    let working = Facts {
        stage: Some(Stage::Review),
        last_activity_at: Some(at(100)),
        herdr: build(Turn::Working, None),
        ..ready
    };
    assert_eq!(decide(&working, at(10_000)).state, Some(State::FinishingUp));
    let checking = Facts {
        herdr: build(Turn::Working, Some(Check::Running(at(100)))),
        ..ready
    };
    assert_eq!(decide(&checking, at(2800)).state, Some(State::Building));
    assert_eq!(decide(&checking, at(2801)).started_at, Some(at(100)));
}

#[test]
fn recorded_gate_pass_times_out_at_45_minutes_even_without_herdr() {
    let start = at(10_000);
    let review = Facts {
        stage: Some(Stage::Review),
        stage_at: Some(at(100)),
        last_activity_at: Some(at(100)),
        herdr: Herdr::Fresh(None),
        ..ready()
    };
    assert_eq!(decide(&review, at(7299)).state, Some(State::FinishingUp));
    assert_eq!(decide(&review, at(7300)).state, Some(State::Stuck));

    let testing = Facts {
        pending_gate_at: Some(start),
        last_activity_at: Some(at(12_000)),
        ..review
    };
    let running = decide(&testing, at(12_699));
    assert_eq!(running.state, Some(State::FinishingUp));
    assert_eq!(running.reason, Some("Tests running"));
    assert_eq!(running.started_at, Some(start));

    let disconnected = Facts {
        herdr: Herdr::Unavailable,
        ..testing
    };
    let overdue = decide(&disconnected, at(12_700));
    assert_eq!(overdue.state, Some(State::Stuck));
    assert_eq!(overdue.reason, Some("No test result after 45 min"));
    assert_eq!(overdue.started_at, Some(start));
}

#[test]
fn herdr_silence_freezes_live_dependent_clocks() {
    for (turn, fields, state, reason) in [
        (Turn::Working, Facts::default(), State::Building, "Building"),
        (
            Turn::Working,
            Facts::default(),
            State::Stuck,
            "Check running for over 45 minutes",
        ),
        (Turn::Failed, Facts::default(), State::Stuck, "Build failed"),
        (
            Turn::Ended,
            Facts {
                released_at: Some(at(3_000)),
                ..Facts::default()
            },
            State::FinishingUp,
            "Finished, waiting for review",
        ),
    ] {
        let activity =
            (reason == "Check running for over 45 minutes").then_some(Check::Running(at(100)));
        let status = Build {
            turn,
            check: activity
                .or_else(|| (state == State::Building).then_some(Check::Running(at(2_900)))),
        };
        let fresh = Facts {
            herdr: Herdr::Fresh(Some(status)),
            ..fields
        };
        let stale = Facts {
            herdr: Herdr::Last {
                build: Some(status),
                observed_at: at(3_100),
            },
            ..fields
        };
        let answer = decide(&stale, at(10_000));
        assert_eq!((answer.state, answer.reason), (Some(state), Some(reason)));
        assert_eq!(answer, decide(&fresh, at(3_100)));
        assert_eq!(stale.herdr.observed_at(at(10_000)), Some(at(3_100)));
        assert_eq!(stale.herdr.age_seconds(at(10_000)), Some(6_900));
    }
    assert_eq!(Herdr::Unavailable.age_seconds(at(10_000)), None);
    for herdr in [
        Herdr::Unavailable,
        Herdr::Last {
            build: None,
            observed_at: at(200),
        },
    ] {
        for facts in [
            Facts {
                herdr,
                ticket: TicketRecord::Claimed { at: Some(at(100)) },
                ..Facts::default()
            },
            Facts {
                herdr,
                stage: Some(Stage::Review),
                last_activity_at: Some(at(100)),
                ..Facts::default()
            },
            Facts {
                herdr,
                released_at: Some(at(100)),
                ..Facts::default()
            },
        ] {
            assert_ne!(
                decide(
                    &Facts {
                        approved: true,
                        ..facts
                    },
                    at(10_000)
                )
                .state,
                Some(State::Stuck)
            );
        }
    }
}
