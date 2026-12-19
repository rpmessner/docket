---
id: docket-et2
title: "Window tests don't compile after combined merges (board_lanes.rs)"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Redundant: the identical test fix merged via pull request 315 (c337188c); PR 314 closed."
---

## For you
The window's tests compile again on the integration branch, so every build and branch update can run its checks.

## Why now
On 2026-12-17 several approved pull requests were merged together, and two of them each changed `input_tests/board_lanes.rs`; combined, the window tests fail to compile (E0057 at :111, E0061 at :132). Every open build's gate fails until this lands.

## Touches
`crates/docket-window/src/input_tests/board_lanes.rs` only: thread the seed callback through the helper so nothing shadows it.

## Leaves alone
Product code.

## How to check
`cargo test -p docket-window --locked` compiles and passes on the integration tip with this commit.

## Risk or cost
None beyond tests.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: [instruction 330018715136] Owner (owner-chat, 2026-12-17 ~18:45 UTC) asked about PR 314 after saying he has approved or sent back everything. PR 314 (test fix, head 6c1c48ca) has no owner approval on record and may not show on his Pull requests screen; 302, 305 and 306 already carry its fix and 306 has merged. Coordinator: check whether 314 still adds anything to the work branch; if not, close it as superseded and close or release docket-et2 (held on 314), then tell owner-chat t2hd which. If it still adds something, make sure it shows on his Pull requests screen.
