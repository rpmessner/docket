use super::*;

fn deck(id: &str, rank: Deck) -> Card {
    Card {
        ticket: Ticket {
            root: None,
            id: id.into(),
        },
        title: id.into(),
        state: TicketState::OnDeck,
        reason: None,
        age: None,
        round: None,
        conflict: false,
        deck: Some(rank),
        finishing_order: 0,
        terminal: None,
    }
}

#[test]
fn project_keeps_machine_order_after_starting_cards() {
    let page = Lanes {
        cards: vec![
            deck("last", Deck::Unranked),
            deck("fourth", Deck::Queued { place: 4 }),
            deck("first", Deck::Queued { place: 1 }),
            deck("starting", Deck::Starting),
        ],
        ..Lanes::default()
    };
    let visible: Vec<_> = page
        .cards(TicketState::OnDeck)
        .iter()
        .map(|c| (c.title.as_str(), c.deck))
        .collect();
    assert_eq!(
        visible,
        vec![
            ("starting", Some(Deck::Starting)),
            ("first", Some(Deck::Queued { place: 1 })),
            ("fourth", Some(Deck::Queued { place: 4 })),
            ("last", Some(Deck::Unranked))
        ]
    );
}
