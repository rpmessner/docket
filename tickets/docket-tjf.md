---
id: docket-tjf
title: "docket-cli no longer builds without default features since #607"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-s24.1
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Fixed in #613 (commit 8fd1864b): journal helpers build without the window; gate.sh builds docket-cli --no-default-features"
---

## For you
The merge-approval check (verify-merge) runs again: docket's command-line tool builds without the window.

## Why now
#607 (docket-s24.1) added `crates/docket-wire/src/journal.rs`, which imports `docket_platform::journal_options`, only built with the platform's desktop parts. `cargo build --locked -p docket-cli --no-default-features` fails with E0432 at main 5f087a6b and passed at 72d3ad76. verify-merge runs that build, so every merge-policy change fails its gate. scripts/gate.sh doesn't build that way, so the gate didn't catch it.

## Touches
- The interaction log's file opening in docket-wire, or the feature it needs
- scripts/gate.sh gains the no-default-features build, so this can't come back unseen

## Leaves alone
- What the interaction log records

## How to check
`cargo build --locked -p docket-cli --no-default-features` and `cargo test --locked -p docket-core -p docket-cli --no-default-features --test receipt` pass; the window still logs refusals.

## Risk or cost
Small; fixed inside docket-n0r.3's build as its own commit.

## Visual change
No

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
- 2026-12-25 docket: Backlog: Still in Backlog: no approved epic. Mark go to bring it back.
