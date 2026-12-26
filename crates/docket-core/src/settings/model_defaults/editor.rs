//! Save lifecycle, independent of catalog availability and of the window toolkit.
use super::{Catalog, Choices, Kind};

docket_fsm::machine! {
    states { Viewing, Unsaved, Saving, Failed, Saved }
    events { Change, Restore, Discard, Save, Committed, Rejected, Back }
    effects { Edit, RestoreDraft, Write, Keep, Exit, FocusDiscard }
    refusals { Busy, NotEditing, NoWrite }
    transitions {
        Viewing | Unsaved | Failed | Saved + Change => Unsaved / [Edit];
        Viewing | Unsaved | Failed | Saved + Restore => Viewing / [RestoreDraft];
        Unsaved | Failed + Discard => Viewing / [RestoreDraft];
        Unsaved | Failed + Save => Saving / [Write];
        Saving + Committed => Saved / [Keep];
        Saving + Rejected => Failed;
        Viewing + Back => Viewing / [Exit];
        Saved + Back => Saved / [Exit];
        Unsaved + Back => Unsaved / [FocusDiscard];
        Failed + Back => Failed / [FocusDiscard];
    }
    refuse {
        Saving + Change => Busy;
        Saving + Restore => Busy;
        Saving + Discard => Busy;
        Saving + Save => Busy;
        Saving + Back => Busy;
        Viewing | Saved + Discard => NotEditing;
        Viewing | Saved + Save => NotEditing;
        Viewing | Unsaved | Failed | Saved + Committed => NoWrite;
        Viewing | Unsaved | Failed | Saved + Rejected => NoWrite;
    }
}

#[derive(Debug)]
pub struct Editor {
    phase: State,
    saved: Choices,
    draft: Choices,
    catalog: Catalog,
}

impl Editor {
    #[must_use]
    pub fn new(saved: Choices, catalog: Catalog) -> Self {
        Self {
            phase: State::Viewing,
            draft: saved.clone(),
            saved,
            catalog,
        }
    }

    #[must_use]
    pub const fn phase(&self) -> State {
        self.phase
    }

    #[must_use]
    pub const fn saved(&self) -> &Choices {
        &self.saved
    }

    #[must_use]
    pub const fn draft(&self) -> &Choices {
        &self.draft
    }

    #[must_use]
    pub const fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn choose(&mut self, kind: Kind, id: String) {
        if self.draft.get(kind) == id || !self.catalog.allows(kind, &id) {
            return;
        }
        let mut draft = self.draft.clone();
        draft.set(kind, id);
        let event = if draft == self.saved {
            Event::Restore
        } else {
            Event::Change
        };
        let _effects = self.apply(event, Some(&draft));
    }

    #[must_use]
    pub fn action(&mut self, event: Action) -> &'static [Effect] {
        self.apply(
            match event {
                Action::Discard => Event::Discard,
                Action::Save => Event::Save,
                Action::Committed => Event::Committed,
                Action::Rejected => Event::Rejected,
                Action::Back => Event::Back,
            },
            None,
        )
    }

    fn apply(&mut self, event: Event, draft: Option<&Choices>) -> &'static [Effect] {
        let Ok(next) = step(self.phase, event) else {
            return &[];
        };
        self.phase = next.to;
        for effect in next.effects {
            match effect {
                Effect::Edit => {
                    if let Some(draft) = draft {
                        self.draft.clone_from(draft);
                    }
                }
                Effect::RestoreDraft => self.draft.clone_from(&self.saved),
                Effect::Keep => self.saved.clone_from(&self.draft),
                Effect::Write | Effect::Exit | Effect::FocusDiscard => (),
            }
        }
        next.effects
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Discard,
    Save,
    Committed,
    Rejected,
    Back,
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::BTreeSet;

    fn catalog() -> Catalog {
        Catalog::new(
            [super::super::SONNET.to_owned()].into(),
            BTreeSet::new(),
            Vec::new(),
        )
    }

    #[test]
    fn the_editor_applies_a_listed_choice_to_the_draft_only() {
        let original = Choices::default();
        let catalog = catalog();
        let mut editor = Editor::new(original.clone(), catalog);
        editor.choose(Kind::Chats, super::super::SONNET.into());
        assert_eq!(editor.draft.chats, super::super::SONNET);
        assert_eq!(editor.saved, original);
    }

    #[test]
    fn failed_save_keeps_edits_and_allows_one_retry() {
        let original = Choices::default();
        let catalog = catalog();
        let mut editor = Editor::new(original.clone(), catalog);
        editor.choose(Kind::Chats, super::super::SONNET.into());
        assert_eq!(editor.action(Action::Save), [Effect::Write]);
        assert_eq!(editor.action(Action::Save), []);
        assert_eq!(editor.action(Action::Rejected), []);
        assert_eq!(editor.phase(), State::Failed);
        assert_eq!(editor.saved(), &original);
        assert_eq!(editor.draft().chats, super::super::SONNET);
        assert_eq!(editor.action(Action::Back), [Effect::FocusDiscard]);
        assert_eq!(editor.action(Action::Save), [Effect::Write]);
        assert_eq!(editor.action(Action::Committed), [Effect::Keep]);
        assert_eq!(editor.phase(), State::Saved);
        assert_eq!(editor.saved().chats, super::super::SONNET);
    }

    #[test]
    fn discard_is_the_way_back_from_a_failed_save_without_writing() {
        let original = Choices::default();
        let mut editor = Editor::new(original.clone(), catalog());
        editor.choose(Kind::Chats, super::super::SONNET.into());
        assert_eq!(editor.action(Action::Save), [Effect::Write]);
        assert_eq!(editor.action(Action::Rejected), []);
        assert_eq!(editor.action(Action::Discard), [Effect::RestoreDraft]);
        assert_eq!(editor.draft(), &original);
        assert_eq!(editor.action(Action::Back), [Effect::Exit]);
    }

    proptest! {
        #[test]
        fn the_saved_record_only_changes_after_an_in_flight_save_succeeds(
            events in prop::collection::vec(0_u8..7, 0..100),
        ) {
            let mut editor = Editor::new(Choices::default(), catalog());
            for event in events {
                let before = editor.saved().clone();
                let phase = editor.phase();
                match event {
                    0 => editor.choose(Kind::Chats, super::super::SONNET.into()),
                    1 => editor.choose(Kind::Chats, super::super::AUTOMATIC.into()),
                    2 => { prop_assert_eq!(editor.action(Action::Save).contains(&Effect::Write), matches!(phase, State::Unsaved | State::Failed)); }
                    3 => { prop_assert_eq!(editor.action(Action::Committed).contains(&Effect::Keep), phase == State::Saving); }
                    4 => { let _effects = editor.action(Action::Rejected); }
                    5 => { let _effects = editor.action(Action::Discard); }
                    _ => { let _effects = editor.action(Action::Back); }
                }
                if event == 3 && phase == State::Saving {
                    prop_assert_eq!(editor.saved(), editor.draft());
                } else {
                    prop_assert_eq!(editor.saved(), &before);
                }
                prop_assert_eq!(editor.saved() != editor.draft(), matches!(editor.phase(), State::Unsaved | State::Saving | State::Failed));
            }
        }
    }
}
