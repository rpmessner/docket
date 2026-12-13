use super::Edge;
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
mod tests;

type Link<'a> = (&'a str, &'a str);
pub(super) struct Layout<'a> {
    pub cards: BTreeMap<&'a str, (usize, usize)>,
    pub edges: Vec<Edge<'a>>,
}

// Each frontier consists of tickets whose last blocker was in the previous layer.
fn layers<'a>(ids: &[&'a str], links: &[Link<'a>]) -> Option<BTreeMap<&'a str, usize>> {
    let mut pending = BTreeMap::<_, usize>::new();
    let mut outgoing = BTreeMap::<_, Vec<_>>::new();
    for &(a, b) in links {
        let count = pending.entry(b).or_default();
        *count = count.checked_add(1)?;
        outgoing.entry(a).or_default().push(b);
    }
    let mut frontier: Vec<_> = ids
        .iter()
        .copied()
        .filter(|id| !pending.contains_key(id))
        .collect();
    let mut depths = BTreeMap::new();
    let mut layer = 0usize;
    while !frontier.is_empty() {
        for id in std::mem::take(&mut frontier) {
            depths.insert(id, layer);
            for &target in outgoing.get(id).into_iter().flatten() {
                let count = pending.get_mut(target)?;
                *count = count.checked_sub(1)?;
                if *count == 0 {
                    frontier.push(target);
                }
            }
        }
        layer = layer.checked_add(1)?;
    }
    (depths.len() == ids.len()).then_some(depths)
}

// In later layers a source id denotes its reserved slot, never another card.
#[derive(Clone, Default)]
struct Column<'a> {
    order: Vec<&'a str>,
    incoming: Vec<Link<'a>>,
}
impl<'a> Column<'a> {
    fn rows(&self) -> BTreeMap<&'a str, usize> {
        self.order
            .iter()
            .copied()
            .enumerate()
            .map(|(row, id)| (id, row))
            .collect()
    }
}

type Rows<'a> = BTreeMap<&'a str, usize>;

#[derive(Clone, Copy, Default)]
struct Mean {
    sum: usize,
    count: usize,
}
impl Mean {
    fn add(&mut self, row: usize) {
        self.sum = self.sum.saturating_add(row);
        self.count = self.count.saturating_add(1);
    }
    fn cmp(self, other: Self) -> std::cmp::Ordering {
        self.sum
            .saturating_mul(other.count)
            .cmp(&other.sum.saturating_mul(self.count))
    }
}

// Stable ties preserve the previous ordering. A linked slot with no neighbors
// in this direction keeps its current row as its barycenter.
fn sort_rows<'a>(
    order: &mut [&'a str],
    adjacent: &Rows<'a>,
    forward: bool,
    links: &[Link<'a>],
    linked: &BTreeSet<&str>,
) -> Option<()> {
    let mut means = BTreeMap::<_, Mean>::new();
    for &(from, to) in links {
        let (slot, neighbor) = if forward { (to, from) } else { (from, to) };
        means.entry(slot).or_default().add(*adjacent.get(neighbor)?);
    }
    for (row, &id) in order.iter().enumerate() {
        if linked.contains(id) {
            means.entry(id).or_insert(Mean { sum: row, count: 1 });
        }
    }
    order.sort_by(|a, b| match (means.get(a), means.get(b)) {
        (Some(x), Some(y)) => x.cmp(*y),
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    });
    Some(())
}

fn crossings(columns: &[Column<'_>]) -> Option<usize> {
    let mut total = 0usize;
    let mut previous = BTreeMap::new();
    for column in columns {
        let rows = column.rows();
        let mut hops = Vec::new();
        for &(a, b) in &column.incoming {
            let start = *previous.get(a)?;
            let end = *rows.get(b)?;
            // Only strict inversions count: a shared endpoint isn't a crossing.
            let crossed = hops
                .iter()
                .filter(|&&(x, y)| (x < start && y > end) || (x > start && y < end))
                .count();
            total = total.checked_add(crossed)?;
            hops.push((start, end));
        }
        previous = rows;
    }
    Some(total)
}

fn optimize(columns: &mut [Column<'_>], links: &[Link<'_>]) -> Option<()> {
    let linked: BTreeSet<_> = links.iter().flat_map(|&(a, b)| [a, b]).collect();
    columns
        .first_mut()?
        .order
        .sort_by_key(|id| !linked.contains(id));
    let mut best = columns.to_vec();
    let mut score = crossings(columns)?;
    for _ in 0..12 {
        if score == 0 {
            break;
        }
        let before: Vec<_> = columns.iter().map(|c| c.order.clone()).collect();
        for forward in [true, false] {
            if forward {
                let mut previous = Rows::new();
                for col in &mut *columns {
                    sort_rows(&mut col.order, &previous, true, &col.incoming, &linked)?;
                    previous = col.rows();
                }
            } else {
                let mut next = Rows::new();
                let mut outgoing = &[][..];
                for col in columns.iter_mut().rev() {
                    sort_rows(&mut col.order, &next, false, outgoing, &linked)?;
                    next = col.rows();
                    outgoing = &col.incoming;
                }
            }
            let candidate = crossings(columns)?;
            if candidate < score {
                best.clone_from_slice(columns);
                score = candidate;
            }
        }
        if columns.iter().map(|c| &c.order).eq(&before) {
            break;
        }
    }
    columns.clone_from_slice(&best);
    Some(())
}

// Only bends consume space. Downward bundles run leftmost, lowest first;
// upward bundles follow, highest first. A straight arrival shares its bundle.
fn tracks<'a>(column: &Column<'a>, left: &Rows<'a>, right: &Rows<'a>) -> Option<Rows<'a>> {
    let mut bundles = BTreeMap::<_, Mean>::new();
    for &(a, b) in &column.incoming {
        let source = *left.get(a)?;
        if source != *right.get(b)? {
            bundles.entry(b).or_default().add(source);
        }
    }
    let mut ordered = Vec::new();
    for (id, mean) in bundles {
        let dest = *right.get(id)?;
        let down = mean.sum < dest.saturating_mul(mean.count);
        ordered.push((
            !down,
            if down {
                usize::MAX.saturating_sub(dest)
            } else {
                dest
            },
            id,
        ));
    }
    ordered.sort_unstable();
    Some(
        ordered
            .into_iter()
            .enumerate()
            .map(|(i, (_, _, id))| (id, i))
            .collect(),
    )
}

pub(super) fn arrange<'a>(ids: Vec<&'a str>, links: &[Link<'a>]) -> Option<Layout<'a>> {
    let depths = layers(&ids, links)?;
    let mut columns = vec![Column::default(); depths.values().max()?.checked_add(1)?];
    for &id in &ids {
        columns.get_mut(*depths.get(id)?)?.order.push(id);
    }
    let mut reserved = BTreeSet::new();
    for &(a, b) in links {
        let end = *depths.get(b)?;
        for layer in depths.get(a)?.checked_add(1)?..end {
            if reserved.insert((layer, a)) {
                let column = columns.get_mut(layer)?;
                column.order.push(a);
                column.incoming.push((a, a));
            }
        }
        columns.get_mut(end)?.incoming.push((a, b));
    }
    optimize(&mut columns, links)?;
    let rows: Vec<_> = columns.iter().map(Column::rows).collect();
    let mut gutters = Vec::new();
    for (i, col) in columns.iter().enumerate().skip(1) {
        gutters.push(tracks(col, rows.get(i.checked_sub(1)?)?, rows.get(i)?)?);
    }
    let mut cards = BTreeMap::new();
    for id in ids {
        let layer = *depths.get(id)?;
        cards.insert(id, (layer, *rows.get(layer)?.get(id)?));
    }
    let mut edges = Vec::new();
    for &(from, to) in links {
        let start = *depths.get(from)?;
        let end = *depths.get(to)?;
        let waypoints = rows
            .get(start.checked_add(1)?..end)?
            .iter()
            .map(|r| r.get(from).copied())
            .collect::<Option<_>>()?;
        let (last, via) = gutters.get(start..end)?.split_last()?;
        let tracks = via
            .iter()
            .map(|g| g.get(from).copied())
            .chain([last.get(to).copied()])
            .collect();
        edges.push(Edge {
            from,
            to,
            waypoints,
            tracks,
        });
    }
    Some(Layout { cards, edges })
}
