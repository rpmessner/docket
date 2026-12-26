//! What the settings screen is doing with a project's settings: reading them, showing them,
//! holding unsaved edits, previewing a save, writing it, or showing that the write failed.
//! The core flow (`docket_core::settings`) refuses the same moves; this table is the screen's
//! copy of it plus the one state the core does not have, a write under way.

docket_fsm::machine! {
    states { Loading, Viewing, Unsaved, Preview, Saving, Failed, CantRead }
    events {
        SeeViewing, SeeUnsaved, SeePreview, SeeCantRead,
        Edit, Discard, ShowPreview, KeepEditing, Save, Saved, Stale, SaveFailed
    }
    effects { Change, Discard, Preview, Write }
    refusals { NotReady, Busy, NothingToDiscard, NothingToPreview, NoPreview, CantRead, NotSaving }
    transitions {
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + SeeViewing => Viewing;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + SeeUnsaved => Unsaved;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + SeePreview => Preview;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + SeeCantRead => CantRead;
        Viewing | Unsaved | Preview | Failed + Edit => Unsaved / [Change];
        Unsaved | Preview | Failed | CantRead + Discard => Viewing / [Discard];
        Unsaved | Preview | Failed + ShowPreview => Preview / [Preview];
        Preview + KeepEditing => Unsaved;
        Preview + Save => Saving / [Write];
        Saving + Saved => Viewing;
        Saving + Stale => Preview;
        Saving + SaveFailed => Failed;
    }
    refuse {
        Saving + SeeViewing => Busy;
        Saving + SeeUnsaved => Busy;
        Saving + SeePreview => Busy;
        Saving + SeeCantRead => Busy;
        Loading + Edit => NotReady;
        Saving + Edit => Busy;
        CantRead + Edit => CantRead;
        Loading + Discard => NotReady;
        Saving + Discard => Busy;
        Viewing + Discard => NothingToDiscard;
        Loading + ShowPreview => NotReady;
        Saving + ShowPreview => Busy;
        Viewing + ShowPreview => NothingToPreview;
        CantRead + ShowPreview => CantRead;
        Loading | Viewing | Unsaved | Failed | CantRead + KeepEditing => NoPreview;
        Saving + KeepEditing => Busy;
        Loading | Viewing | Unsaved | Failed | CantRead + Save => NoPreview;
        Saving + Save => Busy;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + Saved => NotSaving;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + Stale => NotSaving;
        Loading | Viewing | Unsaved | Preview | Failed | CantRead + SaveFailed => NotSaving;
    }
}

impl Default for State {
    fn default() -> Self {
        Self::Loading
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn only_a_save_from_a_preview_writes() {
        for row in TABLE {
            let writes = matches!(&row.result, Ok(s) if s.effects.contains(&Effect::Write));
            assert_eq!(
                writes,
                row.from.contains(&State::Preview) && row.event == Event::Save
            );
        }
    }

    #[test]
    fn a_save_without_a_preview_is_refused() {
        for from in [State::Viewing, State::Unsaved, State::Failed] {
            assert_eq!(step(from, Event::Save), Err(Refused::NoPreview));
        }
    }

    #[test]
    fn discard_returns_to_viewing_and_keep_editing_to_unsaved() {
        for from in [State::Unsaved, State::Preview, State::Failed] {
            assert_eq!(step(from, Event::Discard).map(|s| s.to), Ok(State::Viewing));
        }
        assert_eq!(
            step(State::Preview, Event::KeepEditing).map(|s| s.to),
            Ok(State::Unsaved)
        );
    }

    #[test]
    fn a_failed_save_keeps_the_edits_and_can_be_tried_again() {
        assert_eq!(
            step(State::Saving, Event::SaveFailed).map(|s| s.to),
            Ok(State::Failed)
        );
        assert_eq!(
            step(State::Failed, Event::ShowPreview).map(|s| s.to),
            Ok(State::Preview)
        );
        assert_eq!(
            step(State::Failed, Event::Edit).map(|s| s.to),
            Ok(State::Unsaved)
        );
    }

    #[test]
    fn a_stale_preview_comes_back_as_a_new_preview() {
        assert_eq!(
            step(State::Saving, Event::Stale).map(|s| s.to),
            Ok(State::Preview)
        );
    }

    #[test]
    fn nothing_changes_while_a_write_is_under_way() {
        for event in [Event::Edit, Event::Discard, Event::ShowPreview, Event::Save] {
            assert_eq!(step(State::Saving, event), Err(Refused::Busy));
        }
    }
}
