use super::{Backlog, DiagramState, Pos, Status, Work, graph, point, sum};
use docket_core::{Approval, Decision, Ticket, column::Column};
use std::collections::BTreeMap;

pub(super) const WIDTH: i64 = 210;
pub(super) const HEIGHT: i64 = 46;
const TRACK: i64 = 9;
pub(super) const HEAD: i64 = 7;
// Up to this many half-steps either side of a row's center, each is three pixels.
const REACH: i64 = 6;
const REACH_PX: i64 = 18;

pub(crate) fn approval_label(ticket: &Ticket) -> Option<String> {
    match ticket.decision() {
        Decision::Go(Approval::Own { .. }) => Some("Approved".into()),
        Decision::Go(Approval::Inherited { go_from }) => Some(format!("Approved via {go_from}")),
        Decision::Go(Approval::Settings { .. })
        | Decision::Undecided
        | Decision::Backlog { .. } => None,
    }
}

pub(super) struct Card {
    pub id: String,
    pub title: String,
    pub state: DiagramState,
    pub go: Option<String>,
    pub finished: bool,
    pub sample: super::motion::Sample,
    pub in_review: bool,
    pub stage: Option<super::stages::Stage>,
    pub unblocks: usize,
    pub origin: Pos,
}
impl Card {
    fn new(
        node: &graph::Node<'_>,
        repo: &super::Repository,
        review: &super::BTreeSet<&str>,
        live: Option<&super::BTreeSet<String>>,
        stages: Option<&super::stages::Stages>,
        origin: Pos,
    ) -> Self {
        let ticket = node.ticket;
        let state = graph::diagram_state(repo, ticket, live);
        Self {
            id: ticket.id.clone(),
            title: ticket.title.clone(),
            state,
            finished: repo.finished_epic(&ticket.id).is_some(),
            go: repo
                .finished_epic(&ticket.id)
                .map_or_else(|| approval_label(ticket), |_| Some("Finished".into())),
            sample: super::motion::Sample::default(),
            in_review: review.contains(ticket.id.as_str()),
            stage: stages
                .filter(|_| state == Work(Status::Building))
                .and_then(|stages| stages.get(&ticket.id))
                .cloned(),
            unblocks: node.unblocks,
            origin,
        }
    }
}
pub(super) struct Line {
    pub from: String,
    pub source: usize,
    pub to: String,
    pub closed: bool,
    pub points: Vec<Pos>,
}
impl Line {
    pub(super) fn touches(&self, id: &str) -> bool {
        self.from == id || self.to == id
    }
}
pub(super) struct Diagram {
    pub summary: graph::Summary,
    pub saved_column: Option<Column>,
    pub light: u64,
    pub id: String,
    pub title: String,
    pub cards: Vec<Card>,
    pub lines: Vec<Line>,
    pub extent: Pos,
    pub attention: Option<(Pos, Pos)>,
}

fn attention_bounds(cards: &[Card], first_column: i64) -> Option<(Pos, Pos)> {
    let priority = |card: &Card| match card.state {
        Work(Status::Blocked | Status::Building) => 3,
        Work(Status::Ready) => 2,
        Work(Status::Closed | Status::Stalled) | Backlog => u8::from(card.origin.x == first_column),
    };
    let highest = cards.iter().map(priority).max()?;
    cards
        .iter()
        .filter(|card| priority(card) == highest)
        .map(|card| card.origin)
        .fold(None, |bounds, min| {
            let max = sum(min, point(WIDTH, HEIGHT));
            Some(bounds.map_or((min, max), |(a, b)| {
                (
                    point(a.x.min(min.x), a.y.min(min.y)),
                    point(b.x.max(max.x), b.y.max(max.y)),
                )
            }))
        })
}

// Levels are half-steps from a row's center: three pixels each, closer
// together when a busy row needs more than six on one side.
fn reach(epic: &graph::Epic<'_>) -> i64 {
    epic.edges
        .iter()
        .flat_map(|e| &e.levels)
        .map(|l| i64::from(l.unsigned_abs()))
        .max()
        .unwrap_or(0)
        .max(REACH)
}

fn offset(level: i32, reach: i64) -> i64 {
    i64::from(level)
        .saturating_mul(REACH_PX)
        .checked_div(reach)
        .unwrap_or(0)
}

fn index(i: usize) -> i64 {
    i64::try_from(i).unwrap_or(i64::MAX)
}
impl Diagram {
    pub(super) fn use_saved_columns(&mut self, repo: &super::Repository) {
        self.saved_column = repo.get(&self.id).map(Ticket::column);
        for card in &mut self.cards {
            let Some(ticket) = repo.get(&card.id) else {
                continue;
            };
            card.state = match ticket.column() {
                Column::Backlog => Backlog,
                Column::Ready | Column::Review => Work(Status::Ready),
                Column::InProgress => Work(Status::Building),
                Column::Blocked => Work(Status::Blocked),
                Column::Done => Work(Status::Closed),
            };
            card.finished = ticket.column() == Column::Done;
            card.go = (ticket.column() == Column::Ready).then(String::new);
        }
        for line in &mut self.lines {
            line.closed = repo
                .get(&line.from)
                .is_some_and(|ticket| ticket.column() == Column::Done);
        }
        self.attention = attention_bounds(&self.cards, 24);
        let columns = self
            .cards
            .iter()
            .filter_map(|card| Some(repo.get(&card.id)?.column()));
        self.summary = super::map::saved_summary(self.summary.clone(), repo, &self.id, columns);
    }

    pub(super) fn new(
        epic: &graph::Epic<'_>,
        repo: &super::Repository,
        review: &super::BTreeSet<&str>,
        live: Option<&super::BTreeSet<String>>,
        stages: Option<&super::stages::Stages>,
    ) -> Self {
        let tracks = epic
            .edges
            .iter()
            .flat_map(|e| &e.tracks)
            .flatten()
            .max()
            .map_or(0, |i| index(*i).saturating_add(1));
        let gap = TRACK.saturating_mul(tracks).saturating_add(37).max(64);
        let x = |layer| {
            index(layer)
                .saturating_mul(WIDTH.saturating_add(gap))
                .saturating_add(24)
        };
        let y = |row| {
            index(row)
                .saturating_mul(HEIGHT.saturating_add(22))
                .saturating_add(24)
        };
        let reach = reach(epic);
        let center = |row, level| {
            y(row)
                .saturating_add(HEIGHT / 2)
                .saturating_add(offset(level, reach))
        };
        let nodes: BTreeMap<_, _> = epic
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.ticket.id.as_str(), (i, n)))
            .collect();
        let cards: Vec<_> = epic
            .nodes
            .iter()
            .map(|n| Card::new(n, repo, review, live, stages, point(x(n.layer), y(n.row))))
            .collect();
        let mut lines = Vec::new();
        for edge in &epic.edges {
            let (Some((source, a)), Some((_, b))) = (nodes.get(edge.from), nodes.get(edge.to))
            else {
                continue;
            };
            let level = |stop: usize| edge.levels.get(stop).copied().unwrap_or(0);
            let mut row = a.row;
            let mut points = vec![sum(
                point(x(a.layer), center(row, level(0))),
                point(WIDTH, 0),
            )];
            let stops = edge.waypoints.iter().copied().chain([b.row]);
            for (i, (next, track)) in stops.zip(&edge.tracks).enumerate() {
                if let Some(lane) = track
                    && next != row
                {
                    let bend = x(a.layer.saturating_add(i))
                        .saturating_add(WIDTH + 14)
                        .saturating_add(TRACK.saturating_mul(index(*lane)));
                    points.extend([
                        point(bend, center(row, level(i))),
                        point(bend, center(next, level(i.saturating_add(1)))),
                    ]);
                }
                row = next;
            }
            points.push(point(
                x(b.layer).saturating_sub(HEAD),
                center(b.row, level(edge.tracks.len())),
            ));
            lines.push(Line {
                from: edge.from.to_owned(),
                source: *source,
                to: edge.to.to_owned(),
                closed: matches!(a.state, Status::Closed),
                points,
            });
        }
        let last = epic.nodes.iter().map(|n| n.layer).max().unwrap_or_default();
        let bottom = epic
            .nodes
            .iter()
            .map(|n| n.row)
            .chain(epic.edges.iter().flat_map(|e| e.waypoints.iter().copied()))
            .max()
            .unwrap_or_default();
        Self {
            summary: epic.summary(repo),
            saved_column: None,
            light: 0,
            id: epic.id.to_owned(),
            title: epic.title.to_owned(),
            attention: attention_bounds(&cards, x(0)),
            cards,
            lines,
            extent: point(
                x(last).saturating_add(WIDTH + 24),
                y(bottom).saturating_add(HEIGHT + 24),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attention_falls_back_to_ready_then_the_first_column() {
        let card = |state, x, y| Card {
            id: String::new(),
            title: String::new(),
            state,
            go: None,
            finished: false,
            sample: super::super::motion::Sample::default(),
            in_review: false,
            stage: None,
            unblocks: 0,
            origin: point(x, y),
        };
        let mut cards = [
            card(Work(Status::Closed), 24, 24),
            card(Backlog, 24, 92),
            card(Work(Status::Ready), 298, 92),
            card(Work(Status::Stalled), 298, 160),
        ];
        assert_eq!(
            attention_bounds(&cards, 24),
            Some((point(298, 92), point(508, 138)))
        );
        cards[2].state = Work(Status::Closed);
        assert_eq!(
            attention_bounds(&cards, 24),
            Some((point(24, 24), point(234, 138)))
        );
    }
}
