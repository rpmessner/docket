use super::*;

#[test]
fn the_same_raw_answer_supplies_a_state_label_and_reason() {
    let now = Timestamp::UNIX_EPOCH;
    for (record, reason) in [
        (Unreadable::Hold, "Its hold can't be read"),
        (Unreadable::Question, "Its question can't be read"),
    ] {
        let facts = Facts {
            unreadable: Some(record),
            herdr: Herdr::Fresh(Some(Build {
                turn: Turn::Failed,
                check: None,
            })),
            ..Facts::default()
        };
        let view = Display::new(ticket_state::decide(&facts, now), now);
        assert_eq!(view.status.label(), "Blocked");
        assert_eq!(view.reason.as_deref(), Some(reason));
    }
}

#[test]
fn the_display_preserves_the_place_in_the_machine_wide_line() {
    let now = Timestamp::UNIX_EPOCH;
    for (place, expected) in [
        (3, "3rd in line"),
        (13, "13th in line"),
        (21, "21st in line"),
    ] {
        let view = Display::new(
            ticket_state::decide(
                &Facts {
                    approved: true,
                    slot: Slot::Queued {
                        place,
                        continues: false,
                    },
                    ..Facts::default()
                },
                now,
            ),
            now,
        );
        assert_eq!(view.reason.as_deref(), Some(expected));
    }
}
