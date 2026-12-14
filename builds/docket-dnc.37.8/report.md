# docket-dnc.37.8 — Graph epic map

Clean on `feat/docket-dnc.37.8-epic-map`, base `43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6`. No push, PR, merge or ticket edits.

- `a6ef18f0511dfaf375dd5c168b8a4e2be8429041` core grouping and counts
- `beb6f8484fba0418f3d2e6a10aacefd1caaba762` window, control interface and rendered tests
- `dc1a1f107ffa8c7224704c3874c736b3356ff2c0` README and decision 41

## Try it

From `/home/rpmessner/dev/utils/docket-epic-map`, run `target/debug/docket ui` with a configured checkout with at least three Graph pages. Choose Graph. Filter Active, scroll, click a tile, then press Escape. The same filtered position returns. Tab to a tile and press Enter. In a scratch repo only, hover Mark N go to check IDs, click and Undo. The scope is all Graph pages, even while filtered. As in .37.7, the click confirms the preview; there is no separate modal.

For an isolated window you own, verify PID and repo with `target/debug/docket ui state`. With Graph open, try `ui send graph map cross-blocked`, `ui send graph focus ID`, `ui send graph map` using that binary and a real epic ID. Verified on scratch rail: `graph_mode` map → focus → map, `epic` null → test-3 → null and `graph_filter` cross-blocked throughout. `map_scroll` is the signed vertical offset.

## State table

`graph/map.rs`, per Graph viewport. Initial: the existing empty view for zero pages, Focus on the first page (unfinished first) for one or two, Map/All for three or more. Explicit Board target opens its graph. Two pages keep previous/next; one has no arrows. Both have Epic map. The viewport keeps the filter and ScrollHandle through focus and reload.

| From | Open ID | Return | Filter |
| --- | --- | --- | --- |
| Map | Focus, fit | refuse already here | Map, rewind |
| Focus | Focus, fit | Map, keep offset | Map, rewind |

`docket-core/src/graph/summary.rs`, first matching row wins:

| Children of a Graph epic | Group |
| --- | --- |
| All closed | Finished, name and total |
| Any building, ready or effective Go | Active, even with outside blockers |
| Any remaining child waiting on a known unresolved ticket in another epic | Cross-blocked |
| Otherwise | Idle |

Go counts open direct or inherited decisions once; ready and Go may overlap. No change to membership (epics with children), Board-only tickets, Mark go eligibility or Undo. Only Active dots pulse on the map. Reduced motion uses the existing static sample.

## Evidence and review

`evidence/{before,after}-{rail,tram}-{1198,1014,658,480}.png`: made-up rail (20 epics, 3 active, 1 cross-blocked, 1 idle, 15 finished) and tram (2), 768 high. Widths are logical window pixels: 1198 and 1014 split, 658 and 480 narrow. [Wide map](evidence/after-rail-1198.png) · [Narrow map](evidence/after-rail-480.png) · [Two epics](evidence/after-tram-480.png). Draft images show the intermediate design. Workspace 15 silent, separate scratch XDG homes. All scratch windows closed; only PID 924874 remained, runtime `/run/user/1000`, not `/tmp/dnc378/run`.

Density critique: content priority and progressive disclosure pass. Active work leads and detail replaces the grid. Scanning: draft finished tiles consumed too much vertical space, so reduced padding. Draft 480 focus title truncated; now on its own line. Fitts's law: the whole tile is the target, including compressed rows. Narrow maps scroll rather than shrinking text. No overlaps seen in the fixtures.

- `epic_group_precedence`, `map_transitions`: test-first tables. `go_lights_follow_direct_and_inherited_approval` now asserts summary counts too.
- `input_tests::wake::epic_map`: real GPUI clicks at 1198, 658, 480. One/two-page defaults and return, all 20 targets, every filter and animation scheduling, 17 marks and Undo verified on disk, wheel → click → reload → return at identical offset/filter, Tab/Enter and Escape. Existing graph batch tests pass.
- `scripted_wire_session_can_only_select_rendered_tickets`: open map alongside an existing reader, reject hidden cards, zoom and invalid targets, refocus with filter. Fixed a dead return button in this case and Escape after keyboard focus during testing.
- Standards against base: `git diff 43c2a1b9...HEAD --check` clean. Protected files unchanged; no new dependencies or lint exceptions. Spec: all ticket checks covered. No blocker links or Board work. Shared integration points: control.rs, wire fields/actions, CLI parser/help, wake tests, README/spec numbering. `.37.9` can extend `Epic::summary`'s blocker scan and use the validated focus/return path. `.37.10` can reuse `EpicGroup`, `Summary`, and extract the group/row layout when adding Board lane counts.

`docket check` valid, no errors; existing warning about stale Go on closed docket-b1n. `scripts/gate.sh` exit 0, 249 window tests passed. Tail abridged:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (414 tests, 0 expectations)
Ran 10 tests in 0.242s
OK
```
