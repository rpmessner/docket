//! Context menu model. Window input and painting live in `popup`.
mod popup;
pub(super) use popup::{Popup, Subject, mark};

#[derive(Clone, Copy)]
pub(super) enum Fix {
    Request,
    Retry,
}

/// Capabilities from the rendered controls, not a second authorization policy.
/// Only resting pull cards, interactive questions, inactive tabs and unparked
/// project chips are targets. A selection inside a card takes precedence.
#[derive(Clone, Copy)]
pub(super) enum Target {
    Ticket { question: bool },
    Pull { screenshots: bool, fix: Option<Fix> },
    Question { evidence: usize },
    Step { command: bool, ticket: bool },
    Tab,
    Project { current: bool, pinned: bool },
    Selection,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Action {
    OpenTicket,
    OpenQuestion,
    OpenPull,
    OpenGithub,
    ViewScreenshots,
    SendBack,
    SendAgain,
    Inspect(usize),
    CopyCommand,
    PreviewTicket,
    SelectTab,
    SelectProject,
    Pin,
    Unpin,
    CopySelection,
}

pub(super) fn items(target: Target) -> Vec<Action> {
    match target {
        Target::Ticket { question } => {
            let mut rows = vec![Action::OpenTicket];
            rows.extend(question.then_some(Action::OpenQuestion));
            rows
        }
        Target::Pull { screenshots, fix } => {
            let mut rows = vec![Action::OpenPull, Action::OpenGithub];
            rows.extend(screenshots.then_some(Action::ViewScreenshots));
            rows.extend(fix.map(|event| match event {
                Fix::Request => Action::SendBack,
                Fix::Retry => Action::SendAgain,
            }));
            rows
        }
        Target::Question { evidence } => (0..evidence).map(Action::Inspect).collect(),
        Target::Step { command, ticket } => {
            let mut rows = Vec::new();
            rows.extend(command.then_some(Action::CopyCommand));
            rows.extend(ticket.then_some(Action::PreviewTicket));
            rows
        }
        Target::Tab => vec![Action::SelectTab],
        Target::Project { current, pinned } => {
            let mut rows = Vec::new();
            rows.extend((!current).then_some(Action::SelectProject));
            rows.push(if pinned { Action::Unpin } else { Action::Pin });
            rows
        }
        Target::Selection => vec![Action::CopySelection],
    }
}

docket_fsm::machine! {
    states { Closed, Open }
    events { Show, Move, Activate, Dismiss }
    effects { Replace, Highlight, Invoke }
    refusals { NotOpen }
    transitions {
        Closed | Open + Show => Open / [Replace];
        Open + Move => Open / [Highlight];
        Open + Activate => Closed / [Invoke];
        Open + Dismiss => Closed;
    }
    refuse {
        Closed + Move => NotOpen;
        Closed + Activate => NotOpen;
        Closed + Dismiss => NotOpen;
    }
}

pub(super) enum Input<K> {
    Open(K, Target),
    Next,
    Previous,
    Hover(usize),
    Activate,
    // Outside press, Escape, scroll, focus loss or target invalidation.
    Dismiss,
}

/// K identifies the exact target (including checkout and revision). The
/// caller must invalidate changed targets before routing another input.
#[derive(Clone, Default)]
pub(super) enum Menu<K> {
    #[default]
    Closed,
    Open {
        key: K,
        rows: Vec<Action>,
        at: usize,
    },
}

impl<K> Menu<K> {
    pub(super) fn highlight(&self) -> Option<Action> {
        match self {
            Self::Closed => None,
            Self::Open { rows, at, .. } => rows.get(*at).copied(),
        }
    }

    pub(super) fn handle(&mut self, input: Input<K>) -> Option<(K, Action)> {
        let (state, cursor) = match self {
            Self::Closed => (State::Closed, 0),
            Self::Open { rows, at, .. } => {
                let last = rows.len().saturating_sub(1);
                let cursor = match &input {
                    Input::Next if *at == last => 0,
                    Input::Next => at.saturating_add(1),
                    Input::Previous => at.checked_sub(1).unwrap_or(last),
                    Input::Hover(index) if *index <= last => *index,
                    Input::Hover(_) | Input::Open(_, _) | Input::Activate | Input::Dismiss => *at,
                };
                (State::Open, cursor)
            }
        };
        let mut replacement = Self::Closed;
        let event = match input {
            Input::Open(key, target) => {
                let rows = items(target);
                if rows.is_empty() {
                    Event::Dismiss
                } else {
                    replacement = Self::Open { key, rows, at: 0 };
                    Event::Show
                }
            }
            Input::Next | Input::Previous | Input::Hover(_) => Event::Move,
            Input::Activate => Event::Activate,
            Input::Dismiss => Event::Dismiss,
        };
        let Ok(next) = step(state, event) else {
            return None;
        };
        let mut invocation = None;
        for effect in next.effects {
            match effect {
                Effect::Replace => *self = std::mem::take(&mut replacement),
                Effect::Highlight => {
                    if let Self::Open { at, .. } = self {
                        *at = cursor;
                    }
                }
                Effect::Invoke => {
                    if let Self::Open { key, rows, at } = std::mem::take(self) {
                        invocation = rows.get(at).map(|action| (key, *action));
                    }
                }
            }
        }
        if next.to == State::Closed {
            *self = Self::Closed;
        }
        invocation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_visible_controls_supply_actions() {
        use Action::{
            CopyCommand, CopySelection, Inspect, OpenGithub, OpenPull, OpenTicket, Pin,
            SelectProject, SelectTab, SendAgain, SendBack, Unpin, ViewScreenshots,
        };
        assert_eq!(items(Target::Ticket { question: false }), [OpenTicket]);
        let pull = |screenshots, fix| items(Target::Pull { screenshots, fix });
        assert_eq!(pull(false, None), [OpenPull, OpenGithub]);
        assert_eq!(
            pull(true, Some(Fix::Request)),
            [OpenPull, OpenGithub, ViewScreenshots, SendBack]
        );
        assert_eq!(
            pull(false, Some(Fix::Retry)),
            [OpenPull, OpenGithub, SendAgain]
        );
        assert_eq!(
            items(Target::Question { evidence: 2 }),
            [Inspect(0), Inspect(1)]
        );
        assert_eq!(
            items(Target::Step {
                command: true,
                ticket: true
            }),
            [CopyCommand, Action::PreviewTicket]
        );
        assert_eq!(
            items(Target::Step {
                command: false,
                ticket: false
            }),
            Vec::<Action>::new()
        );
        assert_eq!(items(Target::Tab), [SelectTab]);
        assert_eq!(
            items(Target::Project {
                current: true,
                pinned: false
            }),
            [Pin]
        );
        assert_eq!(
            items(Target::Project {
                current: false,
                pinned: true
            }),
            [SelectProject, Unpin]
        );
        assert_eq!(items(Target::Selection), [CopySelection]);
    }

    #[test]
    fn activation_follows_wrapped_highlight_and_closes_once() {
        let mut menu = Menu::default();
        assert_eq!(
            menu.handle(Input::Open("a", Target::Question { evidence: 3 })),
            None
        );
        assert_eq!(menu.highlight(), Some(Action::Inspect(0)));
        assert_eq!(menu.handle(Input::Previous), None);
        assert_eq!(menu.highlight(), Some(Action::Inspect(2)));
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.highlight(), Some(Action::Inspect(0)));
        assert_eq!(menu.handle(Input::Hover(1)), None);
        assert_eq!(
            menu.handle(Input::Activate),
            Some(("a", Action::Inspect(1)))
        );
        assert_eq!(menu.handle(Input::Activate), None);
        assert_eq!(menu.highlight(), None);
    }

    #[test]
    fn dismiss_and_empty_replacement_never_dispatch_the_old_action() {
        for cancel in [
            Input::Dismiss,
            Input::Open(2, Target::Question { evidence: 0 }),
        ] {
            let mut menu = Menu::default();
            assert_eq!(menu.handle(Input::Open(1, Target::Selection)), None);
            assert_eq!(menu.handle(cancel), None);
            assert!(matches!(menu, Menu::Closed));
            assert_eq!(menu.handle(Input::Activate), None);
        }
    }

    #[test]
    fn replacement_resets_cursor_and_target() {
        let mut menu = Menu::default();
        assert_eq!(
            menu.handle(Input::Open(1, Target::Question { evidence: 2 })),
            None
        );
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.handle(Input::Open(2, Target::Tab)), None);
        assert_eq!(menu.handle(Input::Hover(8)), None);
        assert_eq!(menu.handle(Input::Activate), Some((2, Action::SelectTab)));
    }

    #[test]
    fn only_open_activation_can_invoke() {
        for row in TABLE {
            for from in row.from {
                assert_eq!(step(*from, row.event), row.result);
                assert_eq!(
                    row.result
                        .is_ok_and(|s| s.effects.contains(&Effect::Invoke)),
                    *from == State::Open && row.event == Event::Activate
                );
            }
        }
    }

    #[test]
    fn ticket_with_waiting_question_offers_its_badge_action() {
        assert_eq!(
            items(Target::Ticket { question: true }),
            [Action::OpenTicket, Action::OpenQuestion]
        );
    }
}
