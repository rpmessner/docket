---
id: docket-geg
title: "Gate: clear the zbus advisory RUSTSEC-2026-0724 that fails cargo-deny"
type: bug
status: closed
priority: 0
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.22
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #635: zbus 6.9.0 and a bounded zbus 5 advisory exception; cargo-deny passes"
stage: "end"
---

## For you
Every docket pull request's gate fails today because of a new zbus security advisory. Until this is fixed, nothing can merge.

## Why now
RUSTSEC-2026-0724 was published against zbus, and cargo-deny in `scripts/gate.sh` refuses it. The lock file on main has zbus 5.19.0 (through accesskit_unix, ashpd 0.13, atspi) and zbus 6.6.0 (through ashpd 0.14, oo7, gpui_platform_linux). Found by docket-nwi.22's gate (`builds/docket-nwi.22/gate-fail-1.log`) on a docs-only change. It blocks the gates of #631, #634 and every open build.

## Touches
- `Cargo.lock`: `cargo update -p zbus@6.6.0` to 6.9.0 or later, which the advisory names as fixed.
- zbus 5: dependents pin `^5`. Use a fixed 5.x release if one exists; otherwise add a narrow `[advisories] ignore` entry for RUSTSEC-2026-0724 in `deny.toml`, with a reason, that matches zbus 5 only.

## Leaves alone
- Any other dependency bump, and any code change.

## How to check
- `cargo deny check` passes on the branch, and the full `scripts/gate.sh` passes.
- If zbus 5 is ignored: the report says why docket is exposed only as a session-bus client (accessibility, portals, keyring) and that the worst case is losing the bus until restart, not code execution.

## Risk or cost
Small lock-file change. Ignoring the zbus 5 advisory accepts a denial-of-service risk on the session bus until upstream crates move to zbus 6.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Created without an approved epic
