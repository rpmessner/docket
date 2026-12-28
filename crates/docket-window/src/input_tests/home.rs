use super::Session;
use crate::home::{Card, Page, Ticket};
use docket_core::ticket_state::{Deck, State};
use docket_wire::{Action, Reply, Request};
use gpui::{KeyDownEvent, Keystroke, Modifiers, PlatformInput};

fn send(s: &mut Session, action: Action) {
    let reply = s.shell.update(&mut s.app, |shell, _| {
        shell.request(Request::Send(action)).0
    });
    assert!(matches!(reply, Reply::State(_)), "{reply:?}");
    s.draw();
}

#[test]
fn home_opens_separately_and_keyboard_expands_the_full_lane() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let cards = (1..=6)
        .map(|place| Card {
            ticket: Ticket {
                root: Some(root.clone()),
                id: format!("test-{place}"),
            },
            title: format!("Queue card {place}"),
            state: State::OnDeck,
            reason: Some("Waiting for a slot".into()),
            age: None,
            round: None,
            conflict: false,
            deck: Some(Deck::Queued { place }),
            finishing_order: 0,
            terminal: None,
        })
        .collect();
    shell.home.fixture(
        root,
        Page {
            cards,
            has_tickets: true,
            has_readable_project: true,
            ..Page::default()
        },
    );
    let mut s = Session::with_shell(shell, dir, 1600., 900.);
    assert_eq!(s.state().tickets, "Dashboard");
    send(&mut s, Action::Home);
    s.draw();
    assert_eq!(s.state().tickets, "Home");
    assert!(s.visible("Queue card 5"));
    assert!(!s.visible("Queue card 6"));
    s.hit("Show 1 more");
    s.draw();
    assert!(s.visible("Queue card 6"));
    s.dispatch(PlatformInput::KeyDown(KeyDownEvent {
        keystroke: Keystroke {
            key: "enter".into(),
            key_char: None,
            modifiers: Modifiers::default(),
        },
        is_held: false,
        prefer_character_input: false,
    }));
    s.draw();
    assert!(!s.visible("Queue card 6"));
    send(&mut s, Action::Board);
    s.draw();
    assert_eq!(s.state().tickets, "Dashboard");
    assert!(!s.visible("Queue card 5"));
}
