---
id: docket-v4f
title: "A dead terminal labelled role=coordinator makes its repo unreachable instead of covered by the global coordinator"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.43
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "A sole labelled coordinator terminal that cannot receive notices falls back to the live global coordinator with a warning naming it (coordinator text and JSON, check warnings, window line); no global stays unreachable; parked wins; spec decision 43 and README updated; gate exits 0. Open: window line not captured; stacked on pull request 145."
---

## What happens
2026-12-14: `docket coordinator --json` reports gw2, we_go_next_dev and form-engine as `unreachable` ("The coordinator cannot receive notices") while a global coordinator is live. In `Route` resolution (crates/docket-core/src/coordinator.rs), exactly one terminal labelled role=coordinator in the checkout that is not a reachable agent returns Unreachable before global coverage is considered, so notices for that repo go nowhere.

## To decide
Whether an unreachable labelled coordinator should fall back to Covered by the global coordinator (with the dead terminal named so someone removes the label), or stay unreachable so the fault is visible. Recommendation: fall back and keep a warning.

## Acceptance
- [ ] The chosen rule is in the spec and tested; `docket coordinator --json` documents the keys for the fallback case
