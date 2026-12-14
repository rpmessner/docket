# docket-dnc.37.9 — Cross-epic links

Clean on `feat/docket-dnc.37.9-cross-epic-links` at `a29b92f380c51fd98736072f2e828ad7b17240f7` (README and decision 45), after `d46d69c81bccca0020e1b22eb1376b4cdff05ef5` (core, Graph, controls and tests). Base `c6b56b38869027e364d5f0f9734f8bdcc08b631d`. No push, PR, merge or ticket changes.

## Try it

In Graph, choose a tile with **Needs**. Click **+N** to list the tickets in place. Follow an underlined name. With All selected, look for the outlined destination tile. With a filter that excludes it, expect its graph instead. Press Escape or click **Back to …** and check the filter, position and expanded list. Open a tile to see the blockers above the chain. Muted foreign text does nothing; the owner switches projects manually.

For the isolated sample, from this checkout `/tmp/dnc379/ui launch 658` opens a silent workspace 15 window. Check `/tmp/dnc379/ui state` for rail and the scratch PID first. Use `/tmp/dnc379/ui send graph`, then `send graph map active`, `send graph follow rail-5 rail-2.1`, `send graph back` with that same wrapper. Expect Active → focused Station lighting → Active with Platform signs outlined. Close the scratch window after testing.

## Data and navigation

`Epic::summary` collects unique unresolved outside tickets in first-seen order from nonclosed children, skipping same-chain edges. `Summary.blockers: Vec<OutsideBlocker>` owns ticket ID, optional title, optional epic ID and title, optional repo name and `resolved` (false for outstanding entries; closed blockers are omitted). Foreign lookup retains epic metadata in a skipped field, without importing foreign tickets. No epic: use ticket ID. Only local Graph pages link. Active keeps the dot and counts, with **Needs Station lighting** underneath. `ui state` adds `graph_blockers` by epic and `graph_highlight`.

State-machine-skeleton: extended the existing Map/Focus table, not a second navigator. From either mode:

| Event | Destination | Effects |
|---|---|---|
| FollowVisible | Map | Save origin, scroll to and outline target |
| FollowHidden | Focus | Save origin, fit target |
| BackMap / BackFocus | Map / Focus | Restore origin by ID, offset, expanded list and camera |
| Open / Filter | Focus / Map | Clear link history, fit / rewind |

The filter never changes on follow/back. Escape and `graph back` retrace nested links, falling back to ordinary map return. Explicit Epic map from Focus clears links; ordinary Return from Map remains refused.

## Evidence

Made-up rail and port, 768 high: [before 658](evidence/before-658.png), [after](evidence/after-658.png), [focus](evidence/focus-658.png), [hidden destination](evidence/follow-658.png), [back](evidence/back-658.png); [before 1198](evidence/before-1198.png), [after](evidence/after-1198.png), [focus](evidence/focus-1198.png), [visible destination](evidence/follow-1198.png). Affordance critique: clickability, state visibility, CTA clarity and discoverability pass in these captures. Underlines distinguish local links and +N from plain foreign text. The selected border leaves filled treatments to actions. No overlaps observed. All scratch windows closed; the only remaining docket PID was 3536518, runtime `/run/user/1000`, not `/tmp/dnc379/run`.

- Red: missing `Summary.blockers`, missing link events/effects. Green: `outside_tickets_in_first_seen_order`, `epic_group_precedence`, `map_transitions`. The fixture confirms dependency iteration is canonical within each child, not raw file order.
- Rendered `input_tests::wake::{epic_links,scrolled_epic_links}` at 1198 and 658: single link, inline list, foreign click, Active with blockers, all filters, focused links, nested back, Escape, wheel and identical nonzero offset. Idle/Finished have no Needs tiles, so tests page from those filters to a waiting graph before following. Existing `epic_map` passed too.
- Live wire: follow rail-2 → rail-1 highlight; back → rail-2 highlight. Active filter rail-5 → Focus rail-2 → Active rail-5. `graph follow rail-3 port-1.1` refused with `No local epic link for this blocker.`
- `docket check` valid, existing stale Go warnings docket-b1n and docket-dnc.42. `RUST_TEST_THREADS=4 scripts/gate.sh` exit 0, 256 window tests passed. Tail abridged:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (430 tests, 0 expectations)
Ran 10 tests in 0.295s
OK
```

## Standards

Ready. `git diff c6b56b3...HEAD --check` clean. No protected edits, lint exceptions or new dependencies. Table tests cover every pair. Core owns membership and classification; window only looks up navigation destinations.

## Spec

Ready. All four ticket boxes covered above. No cross-project navigation. Board and picker changes belong to sibling builds and were not judged.

## Risk

`Summary` now owns a vector and is Clone, not Copy. Borrow summaries in sibling tile code. Coordinate merges in map.rs, control.rs, wire, CLI and docs. New wire state fields default on deserialization; existing tests and live CLI passed. Foreign targets are rejected before changing views (live proof above). Rerun `cargo test -p docket-window --lib epic_links --locked` after integration.
