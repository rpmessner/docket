//! What the Projects menu is doing with the saved order: browsing, holding a row by its grip,
//! writing the new order, or showing that the write failed. A drag, a keyboard move and a retry
//! all go through this table, so they write the order the same way.

docket_fsm::machine! {
    states { Browsing, Dragging, Saving, Failed }
    events { Grab, Drop, KeyMove, Cancel, Saved, WriteFailed }
    effects { WriteOrder }
    refusals { NotDragging, Busy, NotSaving }
    transitions {
        Browsing | Failed | Dragging + Grab => Dragging;
        Dragging + Drop => Saving / [WriteOrder];
        Dragging + Cancel => Browsing;
        Browsing | Failed + KeyMove => Saving / [WriteOrder];
        Failed + Cancel => Browsing;
        Saving + Saved => Browsing;
        Saving + WriteFailed => Failed;
    }
    refuse {
        Browsing | Failed | Saving + Drop => NotDragging;
        Dragging + KeyMove => Busy;
        Saving + KeyMove => Busy;
        Saving + Grab => Busy;
        Browsing + Cancel => NotDragging;
        Saving + Cancel => Busy;
        Browsing | Dragging | Failed + Saved => NotSaving;
        Browsing | Dragging | Failed + WriteFailed => NotSaving;
    }
}

impl Default for State {
    fn default() -> Self {
        Self::Browsing
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn only_a_drop_or_a_key_writes_the_order() {
        for row in TABLE {
            let writes = matches!(&row.result, Ok(s) if s.effects.contains(&Effect::WriteOrder));
            if writes {
                assert!(matches!(row.event, Event::Drop | Event::KeyMove));
            }
        }
    }

    #[test]
    fn a_drop_without_a_grab_is_refused() {
        assert_eq!(
            step(State::Browsing, Event::Drop),
            Err(Refused::NotDragging)
        );
    }

    #[test]
    fn a_failed_write_can_be_retried_by_drag_or_key() {
        for event in [Event::Grab, Event::KeyMove] {
            assert!(step(State::Failed, event).is_ok(), "{event:?}");
        }
    }

    #[test]
    fn nothing_starts_while_a_write_is_under_way() {
        for event in [Event::Grab, Event::KeyMove, Event::Cancel] {
            assert_eq!(step(State::Saving, event), Err(Refused::Busy));
        }
    }
}
