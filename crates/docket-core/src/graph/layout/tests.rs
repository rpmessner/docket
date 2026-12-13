use super::arrange;
use proptest::prelude::*;
use std::collections::BTreeMap;

proptest! {
    #[test]
    fn routed_dags(masks in proptest::collection::vec(any::<u16>(), 1..=16)) {
        check_routes(&masks);
    }
}

fn check_routes(masks: &[u16]) {
    let names: Vec<_> = (0..masks.len()).map(|i| format!("task-{i}")).collect();
    let ids: Vec<_> = names.iter().map(String::as_str).collect();
    let mut links = Vec::new();
    for (i, &mask) in masks.iter().enumerate() {
        for (bit, &source) in ids.iter().take(i).enumerate() {
            if mask & (1u16 << bit) != 0 {
                links.push((source, ids[i]));
            }
        }
    }
    let layout = arrange(ids.clone(), &links).unwrap();
    assert_eq!(layout.edges.len(), links.len());
    let mut slots = BTreeMap::new();
    for id in ids {
        let position = layout.cards[id];
        assert!(slots.insert(position, id).is_none());
        let longest = links
            .iter()
            .filter(|(_, to)| *to == id)
            .map(|(from, _)| layout.cards[from].0.saturating_add(1))
            .max()
            .unwrap_or(0);
        assert_eq!(position.0, longest);
    }
    let mut bundles = BTreeMap::new();
    let mut tracks = BTreeMap::new();
    let mut chains = BTreeMap::new();
    for edge in layout.edges {
        let (mut layer, mut row) = layout.cards[edge.from];
        let (end, dest) = layout.cards[edge.to];
        assert_eq!(edge.tracks.len(), end.saturating_sub(layer));
        assert_eq!(edge.waypoints.len().saturating_add(1), edge.tracks.len());
        for (&next, &track) in edge.waypoints.iter().chain([&dest]).zip(&edge.tracks) {
            if row != next {
                assert!(track.is_some());
            }
            assert_eq!(*bundles.entry((layer, next)).or_insert(track), track);
            if let Some(number) = track {
                assert_eq!(*tracks.entry((layer, number)).or_insert(next), next);
            }
            layer = layer.saturating_add(1);
            if layer != end {
                assert!(!layout.cards.values().any(|&card| card == (layer, next)));
                assert_eq!(*slots.entry((layer, next)).or_insert(edge.from), edge.from);
                assert_eq!(*chains.entry((layer, edge.from)).or_insert(next), next);
            }
            row = next;
        }
    }
}

#[test]
fn sweep_uncrosses_independent_paths() {
    let result = arrange(vec!["a", "b", "c", "d"], &[("a", "d"), ("b", "c")]).unwrap();
    assert_eq!(result.cards["a"].1, result.cards["d"].1);
    assert_eq!(result.cards["b"].1, result.cards["c"].1);
}
