//! Context menu model. Window input and painting live in `popup`.
mod popup;
pub(crate) mod row;
pub(super) use popup::{Popup, Subject, mark};

#[derive(Clone, Copy)]
pub(super) enum Fix {
    Request,
    Retry,
}

/// Capabilities from the rendered controls, not a second authorization policy.
/// Only resting pull cards, interactive questions, inactive tabs and unparked
/// project chips are targets. Editor fields and selections inside a card take
/// precedence.
#[derive(Clone, Copy)]
pub(super) enum Target {
    Ticket {
        question: bool,
    },
    Pull {
        screenshots: bool,
        fix: Option<Fix>,
    },
    Question {
        evidence: usize,
    },
    Step {
        command: bool,
        ticket: bool,
    },
    Tab,
    Project {
        current: bool,
        pinned: bool,
    },
    Selection,
    Editor {
        has_selection: bool,
        has_clipboard: bool,
        has_text: bool,
    },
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
    Cut,
    Copy,
    Paste,
    SelectAll,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Item<A = Action> {
    pub(super) action: A,
    pub(super) enabled: bool,
}

impl Item {
    const fn enabled(action: Action) -> Self {
        Self {
            action,
            enabled: true,
        }
    }
}

pub(super) fn items(target: Target) -> Vec<Item> {
    match target {
        Target::Ticket { question } => {
            let mut rows = vec![Item::enabled(Action::OpenTicket)];
            rows.extend(question.then_some(Item::enabled(Action::OpenQuestion)));
            rows
        }
        Target::Pull { screenshots, fix } => {
            let mut rows = vec![
                Item::enabled(Action::OpenPull),
                Item::enabled(Action::OpenGithub),
            ];
            rows.extend(screenshots.then_some(Item::enabled(Action::ViewScreenshots)));
            rows.extend(fix.map(|event| {
                Item::enabled(match event {
                    Fix::Request => Action::SendBack,
                    Fix::Retry => Action::SendAgain,
                })
            }));
            rows
        }
        Target::Question { evidence } => (0..evidence)
            .map(|i| Item::enabled(Action::Inspect(i)))
            .collect(),
        Target::Step { command, ticket } => {
            let mut rows = Vec::new();
            rows.extend(command.then_some(Item::enabled(Action::CopyCommand)));
            rows.extend(ticket.then_some(Item::enabled(Action::PreviewTicket)));
            rows
        }
        Target::Tab => vec![Item::enabled(Action::SelectTab)],
        Target::Project { current, pinned } => {
            let mut rows = Vec::new();
            rows.extend((!current).then_some(Item::enabled(Action::SelectProject)));
            rows.push(Item::enabled(if pinned {
                Action::Unpin
            } else {
                Action::Pin
            }));
            rows
        }
        Target::Selection => vec![Item::enabled(Action::CopySelection)],
        Target::Editor {
            has_selection,
            has_clipboard,
            has_text,
        } => vec![
            Item {
                action: Action::Cut,
                enabled: has_selection,
            },
            Item {
                action: Action::Copy,
                enabled: has_selection,
            },
            Item {
                action: Action::Paste,
                enabled: has_clipboard,
            },
            Item {
                action: Action::SelectAll,
                enabled: has_text,
            },
        ],
    }
}

docket_fsm::machine! {
    states { Closed, OpenDisabled, Open }
    events { Show, ShowDisabled, Move, Activate, Dismiss }
    effects { Replace, Highlight, Invoke }
    refusals { NotOpen, NoEnabledItem }
    transitions {
        Closed | OpenDisabled | Open + Show => Open / [Replace];
        Closed | OpenDisabled | Open + ShowDisabled => OpenDisabled / [Replace];
        Open + Move => Open / [Highlight];
        Open + Activate => Closed / [Invoke];
        OpenDisabled | Open + Dismiss => Closed;
    }
    refuse {
        Closed + Move => NotOpen;
        Closed + Activate => NotOpen;
        Closed + Dismiss => NotOpen;
        OpenDisabled + Move => NoEnabledItem;
        OpenDisabled + Activate => NoEnabledItem;
    }
}

pub(super) enum Input<K, A = Action> {
    Open(K, Vec<Item<A>>),
    Next,
    Previous,
    Hover(usize),
    Activate,
    // Outside press, Escape, scroll, focus loss or target invalidation.
    Dismiss,
}

impl<K> Input<K> {
    fn context(key: K, target: Target) -> Self {
        Self::Open(key, items(target))
    }
}

/// K identifies the exact target (including checkout and revision). The
/// caller must invalidate changed targets before routing another input.
#[derive(Clone, Default)]
pub(super) enum Menu<K, A = Action> {
    #[default]
    Closed,
    Open {
        key: K,
        rows: Vec<Item<A>>,
        at: Option<usize>,
    },
}

fn first_enabled<A>(rows: &[Item<A>]) -> Option<usize> {
    rows.iter().position(|r| r.enabled)
}

fn next_enabled<A>(rows: &[Item<A>], i: usize) -> Option<usize> {
    (i.saturating_add(1)..rows.len())
        .chain(0..=i)
        .find(|&idx| rows.get(idx).is_some_and(|r| r.enabled))
}

fn prev_enabled<A>(rows: &[Item<A>], i: usize) -> Option<usize> {
    (0..i)
        .rev()
        .chain((i..rows.len()).rev())
        .find(|&idx| rows.get(idx).is_some_and(|r| r.enabled))
}

impl<K, A: Copy> Menu<K, A> {
    pub(super) fn highlight(&self) -> Option<A> {
        match self {
            Self::Closed => None,
            Self::Open { rows, at, .. } => at
                .and_then(|i| rows.get(i))
                .filter(|r| r.enabled)
                .map(|r| r.action),
        }
    }

    pub(super) fn handle(&mut self, input: Input<K, A>) -> Option<(K, A)> {
        let (state, cursor) = match self {
            Self::Closed => (State::Closed, None),
            Self::Open {
                rows, at: Some(i), ..
            } => {
                let cursor = match &input {
                    Input::Next => next_enabled(rows, *i),
                    Input::Previous => prev_enabled(rows, *i),
                    Input::Hover(index) if rows.get(*index).is_some_and(|r| r.enabled) => {
                        Some(*index)
                    }
                    Input::Hover(_) | Input::Open(_, _) | Input::Activate | Input::Dismiss => {
                        Some(*i)
                    }
                };
                (State::Open, cursor)
            }
            Self::Open { at: None, .. } => (State::OpenDisabled, None),
        };
        let mut replacement = Self::Closed;
        let event = match input {
            Input::Open(key, rows) => {
                if rows.is_empty() {
                    Event::Dismiss
                } else {
                    let at = first_enabled(&rows);
                    let event = if at.is_some() {
                        Event::Show
                    } else {
                        Event::ShowDisabled
                    };
                    replacement = Self::Open { key, rows, at };
                    event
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
                        invocation = at
                            .and_then(|i| rows.get(i))
                            .filter(|r| r.enabled)
                            .map(|row| (key, row.action));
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
            Copy, CopyCommand, CopySelection, Cut, Inspect, OpenGithub, OpenPull, OpenTicket,
            Paste, Pin, SelectAll, SelectProject, SelectTab, SendAgain, SendBack, Unpin,
            ViewScreenshots,
        };
        let actions = |target| {
            items(target)
                .into_iter()
                .map(|r| r.action)
                .collect::<Vec<_>>()
        };
        assert_eq!(actions(Target::Ticket { question: false }), [OpenTicket]);
        let pull = |screenshots, fix| actions(Target::Pull { screenshots, fix });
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
            actions(Target::Question { evidence: 2 }),
            [Inspect(0), Inspect(1)]
        );
        assert_eq!(
            actions(Target::Step {
                command: true,
                ticket: true
            }),
            [CopyCommand, Action::PreviewTicket]
        );
        assert_eq!(
            actions(Target::Step {
                command: false,
                ticket: false
            }),
            Vec::<Action>::new()
        );
        assert_eq!(actions(Target::Tab), [SelectTab]);
        assert_eq!(
            actions(Target::Project {
                current: true,
                pinned: false
            }),
            [Pin]
        );
        assert_eq!(
            actions(Target::Project {
                current: false,
                pinned: true
            }),
            [SelectProject, Unpin]
        );
        assert_eq!(actions(Target::Selection), [CopySelection]);
        assert_eq!(
            items(Target::Editor {
                has_selection: false,
                has_clipboard: true,
                has_text: true,
            }),
            [
                Item {
                    action: Cut,
                    enabled: false
                },
                Item {
                    action: Copy,
                    enabled: false
                },
                Item {
                    action: Paste,
                    enabled: true
                },
                Item {
                    action: SelectAll,
                    enabled: true
                },
            ]
        );
    }

    #[test]
    fn disabled_editor_rows_are_skipped_by_highlight_navigation_and_activation() {
        let mut menu = Menu::default();
        // Caret only, clipboard ready -> Paste highlighted first; Cut/Copy skipped.
        assert_eq!(
            menu.handle(Input::context(
                "ed",
                Target::Editor {
                    has_selection: false,
                    has_clipboard: true,
                    has_text: true,
                },
            )),
            None
        );
        assert_eq!(menu.highlight(), Some(Action::Paste));
        assert_eq!(menu.handle(Input::Hover(0)), None);
        assert_eq!(menu.highlight(), Some(Action::Paste));
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.highlight(), Some(Action::SelectAll));
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.highlight(), Some(Action::Paste));
        assert_eq!(menu.handle(Input::Previous), None);
        assert_eq!(menu.highlight(), Some(Action::SelectAll));

        // Empty clipboard, text present -> SelectAll highlighted.
        assert_eq!(
            menu.handle(Input::context(
                "ed",
                Target::Editor {
                    has_selection: false,
                    has_clipboard: false,
                    has_text: true,
                },
            )),
            None
        );
        assert_eq!(menu.highlight(), Some(Action::SelectAll));

        // Selection + clipboard -> Cut highlighted first.
        assert_eq!(
            menu.handle(Input::context(
                "ed",
                Target::Editor {
                    has_selection: true,
                    has_clipboard: true,
                    has_text: true,
                },
            )),
            None
        );
        assert_eq!(menu.highlight(), Some(Action::Cut));

        // All disabled (empty field + empty clipboard) -> no highlight; Activate keeps open.
        assert_eq!(
            menu.handle(Input::context(
                "ed",
                Target::Editor {
                    has_selection: false,
                    has_clipboard: false,
                    has_text: false,
                },
            )),
            None
        );
        assert_eq!(menu.highlight(), None);
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.highlight(), None);
        assert_eq!(menu.handle(Input::Activate), None);
        assert!(matches!(menu, Menu::Open { .. }));
    }

    #[test]
    fn activation_follows_wrapped_highlight_and_closes_once() {
        let mut menu = Menu::default();
        assert_eq!(
            menu.handle(Input::context("a", Target::Question { evidence: 3 })),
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
            Input::context(2, Target::Question { evidence: 0 }),
        ] {
            let mut menu = Menu::default();
            assert_eq!(menu.handle(Input::context(1, Target::Selection)), None);
            assert_eq!(menu.handle(cancel), None);
            assert!(matches!(menu, Menu::Closed));
            assert_eq!(menu.handle(Input::Activate), None);
        }
    }

    #[test]
    fn replacement_resets_cursor_and_target() {
        let mut menu = Menu::default();
        assert_eq!(
            menu.handle(Input::context(1, Target::Question { evidence: 2 })),
            None
        );
        assert_eq!(menu.handle(Input::Next), None);
        assert_eq!(menu.handle(Input::context(2, Target::Tab)), None);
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
        assert_eq!(
            step(State::OpenDisabled, Event::Activate),
            Err(Refused::NoEnabledItem)
        );
        assert_eq!(
            step(State::OpenDisabled, Event::Move),
            Err(Refused::NoEnabledItem)
        );
    }

    #[test]
    fn ticket_with_waiting_question_offers_its_badge_action() {
        assert_eq!(
            items(Target::Ticket { question: true }),
            [
                Item::enabled(Action::OpenTicket),
                Item::enabled(Action::OpenQuestion)
            ]
        );
    }
}
