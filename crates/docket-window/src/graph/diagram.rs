use super::{Pos, Shell, point};
use docket_core::{Repository, Ticket, column::Column, graph};
use gpui::{Font, SharedString, TextRun, Window, px, rgb};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

pub(super) const WIDTH: i64 = 194;
pub(super) const HEAD: i64 = 9;
const TRACK: i64 = 8;
pub(super) const PADDING: i64 = 18;
pub(super) const TITLE: i64 = 13;
pub(super) const TITLE_LINE: i64 = 17;
pub(super) const REASON: i64 = 12;
pub(super) const REASON_LINE: i64 = 15;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Key {
    pub root: PathBuf,
    pub id: String,
}

pub(super) struct Card {
    pub key: Key,
    pub title: String,
    pub column: Column,
    pub wait: Option<String>,
    pub holds_up: usize,
    pub origin: Pos,
    pub height: i64,
}

pub(super) struct Line {
    pub from: usize,
    pub to: usize,
    pub closed: bool,
    pub points: Vec<Pos>,
}

pub(super) struct Diagram {
    pub cards: Vec<Card>,
    pub lines: Vec<Line>,
    pub unlinked: usize,
    pub extent: Pos,
    pub attention: Option<(Pos, Pos)>,
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<usize>>,
}

#[derive(Clone)]
pub(super) struct Chain {
    up: BTreeSet<usize>,
    down: BTreeSet<usize>,
}

impl Chain {
    pub(super) fn lights(&self, card: usize) -> bool {
        self.up.contains(&card) || self.down.contains(&card)
    }
    pub(super) fn lights_line(&self, line: &Line) -> bool {
        (self.up.contains(&line.from) && self.up.contains(&line.to))
            || (self.down.contains(&line.from) && self.down.contains(&line.to))
    }
}

fn reach(links: &[Vec<usize>], start: usize) -> BTreeSet<usize> {
    let mut pending = vec![start];
    let mut seen = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if seen.insert(current)
            && let Some(next) = links.get(current)
        {
            pending.extend(next);
        }
    }
    seen
}

impl Card {
    fn new(
        shell: &Shell,
        repo: &Repository,
        ticket: &Ticket,
        window: &Window,
        font: &Font,
    ) -> Self {
        let wait = shell.graph_owner_wait(repo, ticket);
        let title = &ticket.title;
        let height = 34_i64
            .saturating_add(wrapped(window, font, title, TITLE).saturating_mul(TITLE_LINE))
            .saturating_add(wait.as_deref().map_or(0, |text| {
                wrapped(window, font, text, REASON).saturating_mul(REASON_LINE)
            }));
        Self {
            key: Key {
                root: repo.root.clone(),
                id: ticket.id.clone(),
            },
            title: title.clone(),
            column: ticket.column(),
            wait,
            holds_up: 0,
            origin: Pos::default(),
            height,
        }
    }

    fn center(&self) -> i64 {
        self.origin.y.saturating_add(self.height / 2)
    }
}

fn wrapped(window: &Window, font: &Font, text: &str, size: i64) -> i64 {
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: rgb(0).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let lines = window.text_system().shape_text(
        SharedString::from(text),
        super::pixels(size),
        &[run],
        Some(px(168.)),
        None,
    );
    lines.map_or(1, |lines| {
        index(
            lines
                .iter()
                .map(|line| line.wrap_boundaries().len().saturating_add(1))
                .sum(),
        )
    })
}

pub(super) fn index(i: usize) -> i64 {
    i64::try_from(i).unwrap_or(i64::MAX)
}

type InScope<'a> = BTreeMap<(&'a Path, &'a str), (&'a Repository, &'a Ticket)>;

fn scope(shell: &Shell) -> InScope<'_> {
    let epic = shell.home_epic();
    shell
        .ticket_repos()
        .into_iter()
        .flat_map(|repo| {
            repo.list(None, None)
                .into_iter()
                .filter(move |ticket| ticket.on_board() && Shell::epic_includes(epic, repo, ticket))
                .map(move |ticket| ((repo.root.as_path(), ticket.id.as_str()), (repo, ticket)))
        })
        .collect()
}

impl Diagram {
    pub(super) fn new(shell: &Shell, window: &Window, font: &Font) -> Option<Self> {
        let scope = scope(shell);
        let keys: BTreeMap<_, _> = scope
            .keys()
            .enumerate()
            .map(|(index, &key)| (key, index.to_string()))
            .collect();
        let mut links = BTreeSet::new();
        for (&key, &(repo, ticket)) in &scope {
            let to = keys.get(&key)?.as_str();
            for blocker in &ticket.blocked_by {
                let root = if repo.get(blocker).is_some() {
                    Some(repo.root.as_path())
                } else {
                    ticket
                        .foreign_blockers
                        .get(blocker)
                        .and_then(|edge| edge.repo.as_deref())
                };
                if let Some(from) = root.and_then(|root| keys.get(&(root, blocker.as_str()))) {
                    links.insert((from.as_str(), to));
                }
            }
        }
        let linked: BTreeSet<_> = links.iter().flat_map(|&(from, to)| [from, to]).collect();
        let unlinked = scope.len().saturating_sub(linked.len());
        let mut ids = Vec::new();
        let mut cards = Vec::new();
        for (key, (repo, ticket)) in scope {
            let id = keys.get(&key)?.as_str();
            if linked.contains(id) {
                ids.push(id);
                cards.push(Card::new(shell, repo, ticket, window, font));
            }
        }
        let mut diagram = Self {
            outgoing: vec![Vec::new(); cards.len()],
            incoming: vec![Vec::new(); cards.len()],
            cards,
            lines: Vec::new(),
            unlinked,
            extent: point(1, 1),
            attention: None,
        };
        if ids.is_empty() {
            return Some(diagram);
        }
        let links: Vec<_> = links.into_iter().collect();
        let layout = graph::arrange(ids.clone(), &links)?;
        diagram.place(&layout, &ids)?;
        Some(diagram)
    }

    fn place(&mut self, layout: &graph::Layout<'_>, ids: &[&str]) -> Option<()> {
        let positions: BTreeMap<_, _> = ids
            .iter()
            .copied()
            .enumerate()
            .map(|(i, id)| (id, i))
            .collect();
        let grid = Grid::new(layout, &positions, &self.cards)?;
        let slots: Vec<_> = ids
            .iter()
            .map(|id| layout.cards.get(id).copied())
            .collect::<Option<_>>()?;
        for edge in &layout.edges {
            let from = *positions.get(edge.from)?;
            let to = *positions.get(edge.to)?;
            self.outgoing.get_mut(from)?.push(to);
            self.incoming.get_mut(to)?.push(from);
        }
        let adjacent = layout.edges.iter().all(|edge| edge.waypoints.is_empty());
        let compact = if adjacent {
            Some(super::lanes::centers(
                &slots,
                &self.cards,
                &self.incoming,
                &self.outgoing,
            )?)
        } else {
            None
        };
        for (i, (&(layer, row), card)) in slots.iter().zip(&mut self.cards).enumerate() {
            let center = match &compact {
                Some(y) => y.get(i)?,
                None => grid.centers.get(&row)?,
            };
            card.origin = point(grid.x(layer), center.saturating_sub(card.height / 2));
        }
        for incoming in &mut self.incoming {
            incoming.sort_by_key(|&i| self.cards.get(i).map(Card::center));
        }
        for edge in &layout.edges {
            let from = *positions.get(edge.from)?;
            let to = *positions.get(edge.to)?;
            let start = self.cards.get(from)?;
            let end = self.cards.get(to)?;
            let points = if adjacent {
                direct_path(edge, start, end, from, self.incoming.get(to)?)?
            } else {
                grid.path(edge, layout, start, end)?
            };
            self.lines.push(Line {
                from,
                to,
                closed: start.column == Column::Done,
                points,
            });
        }
        self.summarize()
    }

    fn summarize(&mut self) -> Option<()> {
        for i in 0..self.cards.len() {
            if matches!(self.cards.get(i)?.column, Column::Blocked | Column::Done) {
                continue;
            }
            let count = reach(&self.outgoing, i)
                .into_iter()
                .filter(|&j| {
                    i != j
                        && self
                            .cards
                            .get(j)
                            .is_some_and(|card| card.column != Column::Done)
                })
                .count();
            self.cards.get_mut(i)?.holds_up = count;
        }
        let right = self.cards.iter().map(|card| card.origin.x).max()?;
        let bottom = self
            .cards
            .iter()
            .map(|card| card.origin.y.saturating_add(card.height))
            .chain(
                self.lines
                    .iter()
                    .flat_map(|line| line.points.iter().map(|point| point.y)),
            )
            .max()?;
        self.extent = point(
            right.saturating_add(WIDTH + PADDING),
            bottom.saturating_add(PADDING),
        );
        self.attention = self
            .cards
            .iter()
            .filter(|card| matches!(card.column, Column::Blocked | Column::InProgress))
            .fold(None, |bounds, card| {
                let min = card.origin;
                let max = super::sum(min, point(WIDTH, card.height));
                Some(bounds.map_or((min, max), |(a, b): (Pos, Pos)| {
                    (
                        point(a.x.min(min.x), a.y.min(min.y)),
                        point(b.x.max(max.x), b.y.max(max.y)),
                    )
                }))
            });
        Some(())
    }

    pub(super) fn chain(&self, index: usize) -> Chain {
        Chain {
            up: reach(&self.incoming, index),
            down: reach(&self.outgoing, index),
        }
    }

    pub(super) fn index(&self, key: &Key) -> Option<usize> {
        self.cards.iter().position(|card| &card.key == key)
    }
}

struct Grid {
    gap: i64,
    centers: BTreeMap<usize, i64>,
    level_limit: i64,
}

impl Grid {
    fn new(
        layout: &graph::Layout<'_>,
        positions: &BTreeMap<&str, usize>,
        cards: &[Card],
    ) -> Option<Self> {
        let tracks = layout
            .edges
            .iter()
            .flat_map(|e| e.tracks.iter().flatten())
            .max()
            .copied()
            .unwrap_or(0);
        let gap = TRACK.saturating_mul(index(tracks)).saturating_add(50);
        let mut rows = BTreeMap::<usize, i64>::new();
        for (&id, &(_, row)) in &layout.cards {
            let card = cards.get(*positions.get(id)?)?;
            rows.entry(row)
                .and_modify(|height| *height = (*height).max(card.height))
                .or_insert(card.height);
        }
        for row in layout.edges.iter().flat_map(|e| &e.waypoints) {
            rows.entry(*row).or_insert(51);
        }
        let mut bottom = PADDING;
        let centers: BTreeMap<_, _> = rows
            .into_iter()
            .map(|(row, height)| {
                let center = bottom.saturating_add(height / 2);
                bottom = bottom.saturating_add(height).saturating_add(35);
                (row, center)
            })
            .collect();
        let level_limit = layout
            .edges
            .iter()
            .flat_map(|e| &e.levels)
            .map(|level| i64::from(level.unsigned_abs()))
            .max()
            .unwrap_or(0)
            .max(6);
        Some(Self {
            gap,
            centers,
            level_limit,
        })
    }

    fn x(&self, layer: usize) -> i64 {
        index(layer)
            .saturating_mul(WIDTH.saturating_add(self.gap))
            .saturating_add(PADDING)
    }

    fn path(
        &self,
        edge: &graph::Edge<'_>,
        layout: &graph::Layout<'_>,
        start: &Card,
        end: &Card,
    ) -> Option<Vec<Pos>> {
        let &(layer, mut row) = layout.cards.get(edge.from)?;
        let &(_, target_row) = layout.cards.get(edge.to)?;
        let level = |at: usize| {
            i64::from(edge.levels.get(at).copied().unwrap_or(0))
                .saturating_mul(18)
                .checked_div(self.level_limit)
                .unwrap_or_default()
        };
        let mut points = vec![point(
            start.origin.x.saturating_add(WIDTH),
            start.center().saturating_add(level(0)),
        )];
        for (i, (next, track)) in edge
            .waypoints
            .iter()
            .copied()
            .chain([target_row])
            .zip(&edge.tracks)
            .enumerate()
        {
            if let Some(track) = track
                && row != next
            {
                let bend = self
                    .x(layer.saturating_add(i))
                    .saturating_add(WIDTH + 22)
                    .saturating_add(TRACK.saturating_mul(index(*track)));
                points.push(point(
                    bend,
                    self.centers.get(&row)?.saturating_add(level(i)),
                ));
                points.push(point(
                    bend,
                    self.centers
                        .get(&next)?
                        .saturating_add(level(i.saturating_add(1))),
                ));
            }
            row = next;
        }
        points.push(point(
            end.origin.x.saturating_sub(HEAD),
            end.center().saturating_add(level(edge.tracks.len())),
        ));
        Some(points)
    }
}

fn direct_path(
    edge: &graph::Edge<'_>,
    start: &Card,
    end: &Card,
    from: usize,
    sources: &[usize],
) -> Option<Vec<Pos>> {
    let rank = index(sources.iter().position(|&i| i == from)?);
    let last_rank = index(sources.len().saturating_sub(1));
    let spread = rank
        .saturating_mul(2)
        .saturating_sub(last_rank)
        .saturating_mul(7)
        .checked_div(last_rank.max(1))?;
    let y = end.center().saturating_add(spread);
    let from_x = start.origin.x.saturating_add(WIDTH);
    let to_x = end.origin.x.saturating_sub(HEAD);
    let track = edge.tracks.first().copied().flatten().unwrap_or(0);
    let bend = from_x
        .saturating_add(22)
        .saturating_add(TRACK.saturating_mul(index(track)));
    Some(vec![
        point(from_x, start.center()),
        point(bend, start.center()),
        point(bend, y),
        point(to_x, y),
    ])
}
