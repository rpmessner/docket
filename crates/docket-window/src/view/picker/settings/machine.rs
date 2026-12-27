//! What the settings screen is doing with a project's settings: reading them, showing them,
//! holding unsaved edits, previewing a save, writing it, or showing that the write failed.
//! The core flow (`docket_core::settings`) refuses the same moves; this table is the screen's
//! copy of it plus the one state the core does not have, a write under way.

docket_fsm::machine! {
    states { Loading, Viewing, Unsaved, Preview, Conflict, Saving, Failed, CantRead }
    events {
        SeeViewing, SeeUnsaved, SeePreview, SeeConflict, SeeCantRead,
        Edit, Discard, ShowPreview, BeginSpecialPreview, KeepEditing, Resolve, Save, Saved, Stale, SaveFailed
    }
    effects { Change, Discard, Preview, Resolve, Write }
    refusals { NotReady, Busy, NothingToDiscard, NothingToPreview, NoPreview, CantRead, NotSaving, NeedsChoice, NoConflict }
    transitions {
        Loading | Viewing | Unsaved | Preview | Conflict | Failed | CantRead + SeeViewing => Viewing;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed | CantRead + SeeUnsaved => Unsaved;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed + SeePreview => Preview;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed + SeeConflict => Conflict;
        CantRead + SeePreview => Unsaved;
        CantRead + SeeConflict => Unsaved;
        Loading | Viewing | Unsaved | Preview | Conflict | Saving | Failed | CantRead + SeeCantRead => CantRead;
        Viewing | Unsaved | Preview | Failed + Edit => Unsaved / [Change];
        Unsaved | Preview | Conflict | Failed + Discard => Viewing / [Discard];
        Unsaved | Preview | Conflict | Failed + ShowPreview => Preview / [Preview];
        Viewing + BeginSpecialPreview => Preview / [Preview];
        Preview | Conflict + KeepEditing => Unsaved;
        Conflict + Resolve => Conflict / [Resolve];
        Preview + Save => Saving / [Write];
        Saving + Saved => Viewing;
        Saving + Stale => Preview;
        Saving + SaveFailed => Failed;
    }
    refuse {
        Saving + SeeViewing => Busy;
        Saving + SeeUnsaved => Busy;
        Saving + SeePreview => Busy;
        Saving + SeeConflict => Busy;
        Loading | Unsaved | Preview | Conflict | Saving | Failed | CantRead + BeginSpecialPreview => NotReady;
        Loading + Edit => NotReady;
        Conflict + Edit => NeedsChoice;
        Saving + Edit => Busy;
        CantRead + Edit => CantRead;
        Loading + Discard => NotReady;
        Saving + Discard => Busy;
        Viewing + Discard => NothingToDiscard;
        CantRead + Discard => CantRead;
        Loading + ShowPreview => NotReady;
        Saving + ShowPreview => Busy;
        Viewing + ShowPreview => NothingToPreview;
        CantRead + ShowPreview => CantRead;
        Loading | Viewing | Unsaved | Failed | CantRead + KeepEditing => NoPreview;
        Saving + KeepEditing => Busy;
        Loading | Viewing | Unsaved | Preview | Saving | Failed | CantRead + Resolve => NoConflict;
        Loading | Viewing | Unsaved | Failed | CantRead + Save => NoPreview;
        Conflict + Save => NeedsChoice;
        Saving + Save => Busy;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed | CantRead + Saved => NotSaving;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed | CantRead + Stale => NotSaving;
        Loading | Viewing | Unsaved | Preview | Conflict | Failed | CantRead + SaveFailed => NotSaving;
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
    fn unreadable_settings_keep_edits_but_require_a_fresh_preview_on_retry() {
        for from in [
            State::Viewing,
            State::Unsaved,
            State::Preview,
            State::Saving,
        ] {
            assert_eq!(
                step(from, Event::SeeCantRead).map(|s| s.to),
                Ok(State::CantRead)
            );
        }
        assert_eq!(
            step(State::CantRead, Event::SeeViewing).map(|s| s.to),
            Ok(State::Viewing)
        );
        assert_eq!(
            step(State::CantRead, Event::SeeUnsaved).map(|s| s.to),
            Ok(State::Unsaved)
        );
        assert_eq!(
            step(State::CantRead, Event::SeePreview).map(|s| s.to),
            Ok(State::Unsaved)
        );
        for event in [Event::Edit, Event::Discard, Event::ShowPreview, Event::Save] {
            assert!(step(State::CantRead, event).is_err(), "{event:?}");
        }
    }

    #[test]
    fn an_overlap_must_be_resolved_before_a_save() {
        assert_eq!(
            step(State::Conflict, Event::Save),
            Err(Refused::NeedsChoice)
        );
        assert_eq!(
            step(State::Conflict, Event::Resolve).unwrap().effects,
            [Effect::Resolve]
        );
        assert_eq!(
            step(State::Conflict, Event::SeePreview).unwrap().to,
            State::Preview
        );
        assert_eq!(
            step(State::Conflict, Event::SeeCantRead).unwrap().to,
            State::CantRead
        );
    }

    #[test]
    fn nothing_changes_while_a_write_is_under_way() {
        for event in [Event::Edit, Event::Discard, Event::ShowPreview, Event::Save] {
            assert_eq!(step(State::Saving, event), Err(Refused::Busy));
        }
    }
}
