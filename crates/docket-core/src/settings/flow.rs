//! Changing settings, as the spec's state table (project settings, "State: changing settings").
//! The store derives the state from what is on disk, asks `step` what a command may do, and
//! carries out the effects. Three rules hold by construction: a save writes the document the
//! last preview showed (`WriteVersion` only leaves `Preview`), nothing saves while settings
//! can't be read, and edits end only by `Discard` or `Save`.

docket_fsm::machine! {
    states { Viewing, Unsaved, Preview, CantRead }
    events { Change, Discard, Preview, Save, SaveStale, SaveFailed, Restore, TemplateUpdate }
    effects { WriteDraft, DropDraft, WritePreview, DropPreview, WriteVersion }
    refusals { NothingToPreview, NoPreview, EditsPending, CantRead, NotSaving }
    transitions {
        Viewing + Change => Unsaved / [WriteDraft];
        Unsaved + Change => Unsaved / [WriteDraft];
        Preview + Change => Unsaved / [WriteDraft, DropPreview];
        Viewing + Discard => Viewing;
        Unsaved + Discard => Viewing / [DropDraft];
        Preview + Discard => Viewing / [DropDraft, DropPreview];
        CantRead + Discard => CantRead / [DropDraft, DropPreview];
        Unsaved + Preview => Preview / [WritePreview];
        Preview + Preview => Preview / [WritePreview];
        Preview + Save => Viewing / [WriteVersion, DropDraft, DropPreview];
        Preview + SaveStale => Preview / [WritePreview];
        Preview + SaveFailed => Unsaved / [DropPreview];
        Viewing + Restore => Preview / [WriteDraft, WritePreview];
        Viewing + TemplateUpdate => Preview / [WriteDraft, WritePreview];
    }
    refuse {
        Viewing + Preview => NothingToPreview;
        Viewing | Unsaved + Save => NoPreview;
        Viewing | Unsaved + SaveStale => NoPreview;
        Viewing | Unsaved | CantRead + SaveFailed => NotSaving;
        Unsaved | Preview + Restore => EditsPending;
        Unsaved | Preview + TemplateUpdate => EditsPending;
        CantRead + Change => CantRead;
        CantRead + Preview => CantRead;
        CantRead + Save => CantRead;
        CantRead + SaveStale => CantRead;
        CantRead + Restore => CantRead;
        CantRead + TemplateUpdate => CantRead;
    }
}

impl Refused {
    /// The reason in the owner's words.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::NothingToPreview => "There are no unsaved changes to preview.",
            Self::NoPreview => {
                "Run settings preview first: a save writes exactly what the last preview showed."
            }
            Self::EditsPending => {
                "There are unsaved changes. Save them or run settings discard first."
            }
            Self::CantRead => "These settings can't be read, so nothing can be changed or saved.",
            Self::NotSaving => "No save was in progress.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Event, Refused, State, TABLE, step};

    #[test]
    fn only_a_preview_state_writes_a_version() {
        for row in TABLE {
            let writes = matches!(&row.result, Ok(s) if s.effects.contains(&Effect::WriteVersion));
            if writes {
                assert_eq!(row.from, &[State::Preview]);
                assert_eq!(row.event, Event::Save);
            }
        }
    }

    #[test]
    fn nothing_saves_while_settings_cannot_be_read() {
        for event in [Event::Save, Event::SaveStale, Event::Restore, Event::Change] {
            assert_eq!(step(State::CantRead, event), Err(Refused::CantRead));
        }
    }

    #[test]
    fn edits_end_only_by_discard_or_save() {
        for row in TABLE {
            let Ok(next) = &row.result else { continue };
            if next.effects.contains(&Effect::DropDraft) {
                assert!(matches!(row.event, Event::Discard | Event::Save), "{row:?}");
            }
        }
        // A failed save, a new preview and more edits keep the draft.
        assert_eq!(
            step(State::Preview, Event::SaveFailed).map(|s| s.to),
            Ok(State::Unsaved)
        );
    }

    #[test]
    fn a_stale_save_previews_again_and_writes_nothing() {
        let next = step(State::Preview, Event::SaveStale).unwrap();
        assert_eq!(next.to, State::Preview);
        assert_eq!(next.effects, [Effect::WritePreview]);
    }
}
