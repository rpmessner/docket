//! In a graph without through-routes, keep a fork together and align a
//! straight chain. Graphs with through-routes keep the router's reserved rows.

use super::diagram::{Card, PADDING};
use std::collections::BTreeMap;

pub(super) fn centers(
    slots: &[(usize, usize)],
    cards: &[Card],
    incoming: &[Vec<usize>],
    outgoing: &[Vec<usize>],
) -> Option<Vec<i64>> {
    let mut layers = BTreeMap::<usize, Vec<(usize, usize)>>::new();
    for (card, &(layer, row)) in slots.iter().enumerate() {
        layers.entry(layer).or_default().push((row, card));
    }
    for layer in layers.values_mut() {
        layer.sort_unstable();
    }
    let mut left = layers.into_values().collect::<Vec<_>>();
    let anchor = left
        .iter()
        .enumerate()
        .max_by_key(|(_, layer)| layer.len())?
        .0;
    let mut right = left.split_off(anchor);
    let mut y = vec![0_i64; cards.len()];
    let stack = |layer: &[(usize, usize)], neighbors: &[Vec<usize>], y: &mut [i64]| -> Option<()> {
        let mut bottom = PADDING;
        let mut previous = None;
        for &(_, card) in layer {
            let height = cards.get(card)?.height;
            let related = previous.is_some_and(|prev| {
                [incoming, outgoing].into_iter().any(|links| {
                    links.get(prev).zip(links.get(card)).is_some_and(
                        |(a, b): (&Vec<usize>, &Vec<usize>)| a.iter().any(|i| b.contains(i)),
                    )
                })
            });
            if previous.is_some() {
                bottom = bottom.saturating_add(if related { 38 } else { 106 });
            }
            let links = neighbors.get(card).map_or(&[][..], Vec::as_slice);
            let ideal = links
                .iter()
                .filter_map(|&i| y.get(i))
                .fold(0_i64, |sum, value| sum.saturating_add(*value))
                .checked_div(super::diagram::index(links.len()))
                .unwrap_or_default();
            let center = ideal.max(bottom.saturating_add(height / 2));
            *y.get_mut(card)? = center;
            bottom = center.saturating_add(height.saturating_add(1) / 2);
            previous = Some(card);
        }
        Some(())
    };
    stack(&right.remove(0), &[], &mut y)?;
    for layer in left.iter().rev() {
        stack(layer, outgoing, &mut y)?;
    }
    for layer in right {
        stack(&layer, incoming, &mut y)?;
    }
    Some(y)
}
