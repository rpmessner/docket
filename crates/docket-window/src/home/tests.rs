use super::*;

// Opt-in: point at `docket ticket-state --all-projects --json` from the same
// frozen checkout and history, with Herdr unavailable and no live forge rows.
#[test]
fn open_ticket_projection_matches_the_passive_report() {
    let Some(path) = std::env::var_os("DOCKET_HOME_PARITY_REPORT").map(PathBuf::from) else {
        return;
    };
    let report: Report = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let now = report.observed_at.parse().unwrap();
    let config = docket_platform::window_config().unwrap();
    let mut shell = Shell::empty(None);
    shell.model = Some(crate::model::Model::read(&config));
    shell.status_slots = crate::display_state::Slots::read(&crate::SlotReading::Loading);
    shell.home.clock = Some(now);
    let repos: BTreeMap<_, _> = shell
        .home_status_repos()
        .map(|repo| (&repo.root, repo))
        .collect();
    let scope: Vec<_> = repos.keys().map(|root| (*root).clone()).collect();
    let lanes = shell.home_lanes(&scope, None);
    let mut cards: BTreeMap<_, _> = lanes
        .cards
        .iter()
        .map(|card| ((card.ticket.root.as_ref(), card.ticket.id.as_str()), card))
        .collect();
    let triage = shell.parity_triage();
    let mut counts = BTreeMap::<&str, usize>::new();
    let mut compared = 0_usize;
    let mut differences = Vec::new();
    for project in &report.projects {
        let Some(repo) = repos.get(&project.root) else {
            if !project.tickets.is_empty() {
                differences.push(format!(
                    "Project missing from Home: {} ({} rows)",
                    project.root.display(),
                    project.tickets.len()
                ));
            }
            continue;
        };
        let list = shell.parity_list(repo);
        let graph = shell.parity_graph(repo);
        let backlog = Shell::parity_backlog(repo);
        for row in &project.tickets {
            compared = compared.saturating_add(1);
            let Some(ticket) = repo.get(&row.id) else {
                differences.push(format!("Missing {}", row.id));
                continue;
            };
            let card = cards.remove(&(Some(&project.root), row.id.as_str()));
            let from_home = card.map(|card| (Some(card.state), card.reason.clone()));
            let from_backlog = backlog.contains(row.id.as_str()).then_some((None, None));
            let from_reader = shell.parity_reader(repo, ticket);
            let from_triage = triage.get(&(project.root.clone(), row.id.clone()));
            if (row.state.is_some() && from_home.is_none())
                || (row.state.is_none() && from_backlog.is_none())
                || from_triage.is_none()
                || !list.contains_key(&row.id)
            {
                differences.push(format!("Missing applicable row for {}", row.id));
            }
            for (view, model) in [
                ("Home", from_home.as_ref()),
                ("List", list.get(&row.id)),
                ("Graph", graph.get(&row.id)),
                ("Triage", from_triage),
                ("Backlog", from_backlog.as_ref()),
                ("Reader", from_reader.as_ref()),
            ] {
                let Some((state, reason)) = model else {
                    continue;
                };
                let count = counts.entry(view).or_default();
                *count = count.saturating_add(1);
                if *state != row.state || *reason != row.reason {
                    differences.push(format!(
                        "{} {view}: model={model:?}; CLI={:?} {:?}",
                        row.id, row.state, row.reason
                    ));
                }
            }
        }
    }
    assert!(compared > 0, "empty parity fixture");
    crate::update::session::save_private(&path.with_extension("views.json"), &counts).unwrap();
    assert!(
        cards.is_empty(),
        "Home has tickets missing in the CLI: {:?}",
        cards.keys().collect::<Vec<_>>()
    );
    assert!(
        differences.is_empty(),
        "{} of {compared} rows differ:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[derive(serde::Deserialize)]
struct Report {
    observed_at: String,
    projects: Vec<Project>,
}

#[derive(serde::Deserialize)]
struct Project {
    root: PathBuf,
    tickets: Vec<Expected>,
}

#[derive(serde::Deserialize)]
struct Expected {
    id: String,
    state: Option<TicketState>,
    reason: Option<String>,
}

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
