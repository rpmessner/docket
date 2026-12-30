---
id: docket-pec
title: "Update zbus and zvariant for two new advisories"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #699"
---

## For you
The full check passes its dependency audit again: docket moves to the fixed zbus and zvariant releases.

## Why now
Two new advisories, RUSTSEC-2026-0740 (zbus 5.19.0) and RUSTSEC-2026-0741 (zvariant 5.15.1), make `cargo deny check advisories` fail on main 793404a4. Every build's gate now reports it as a known failure. The advisories name zbus 5.19.2 and zvariant 5.15.2 as fixed.

## Touches
- `Cargo.lock`: `cargo update -p zbus -p zvariant`, and only the packages that update pulls in
- `deny.toml`: the RUSTSEC-2026-0724 ignore, only if the new zbus also fixes it

## Leaves alone
- Every crate's code and `Cargo.toml` versions
- The other advisory ignores

## How to check
1. `cargo deny check advisories` passes on the branch.
2. The workspace builds and its tests pass, apart from main's known `owner_unfixable_picture_offers_send_back`.
3. The window opens and a ticket's keyring and file-picker paths still work, since zbus carries accessibility, portals and keyring.

## Risk or cost
Small: a lockfile-only patch update of a transitive dependency. If the update needs a newer gpui or accesskit, stop and report instead.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
