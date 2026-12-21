---
id: docket-nwi.31
title: "A test run sent slot notices to the live global coordinator"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-21
close_reason: "PR #490 approved and merged at ebe4d3b2; installed (receipt generation 63 at 5577bb76 includes it); gate passed"
stage: "end"
---

## For you
Tests never send anything to a real Herdr terminal; only fake listeners receive their notices.

## Why now
2026-12-20 about 18:30 EST, the live global coordinator terminal received seven identical messages: '[docket] Slot granted: app-1, build. Start it by 18:44. This repo has no coordinator.' No project uses the prefix app; app-1 is the placeholder ID from docket's help and test fixtures, and docket capacity showed no such grant. Several builds' workspace gates (docket-7kz, docket-p9m.19.7, docket-6fl's repeat) and the docket-p9m.19.6 and docket-nwi.30 builds were running tests then. The wording comes from crates/docket-core/src/coordinator.rs and appears in fixtures in unpark_wake.rs, herdr_snapshot.rs, input_tests/wake.rs, wake/steps.rs and pane_pulls.rs.

## Touches
Whichever test or fixture reached the real Herdr (a real hc on PATH, the user's HC_SOCKET or runtime dir, or a global coordinator lookup that isn't faked), and a guard that makes any test send to a non-fake terminal fail loudly.

## Leaves alone
How real slot notices are sent and worded.

## How to check
Diagnose first: reproduce by running the workspace gate (or the candidate tests) while recording every hc invocation and socket connection outside the test's scratch runtime; name the test and the path it took. After the fix, the same run records zero sends outside scratch runtimes, and a test proves a notice send without a fake fails instead of reaching a real terminal.

## Risk or cost
High until fixed: test runs can message, and could steer, live agents.

## Visual change
No
