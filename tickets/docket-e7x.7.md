---
id: docket-e7x.7
title: "Mac updater can replace a newer hand install with an older release"
type: bug
status: closed
priority: 1
parent: docket-e7x
blocked_by: []
related: ["docket-e7x.4"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "Verified, no new diff: the fix merged in #537 (452424a7, 8b093680) with docket-e7x.4; all four How to check tests pass at 7a422b75 (builds/docket-e7x.7/report.md). Known gap, fails closed: with a legacy CLI and no Docket.app, managed.legacy() reports unmanaged before reading the CLI probe, so it never downgrades but also never adopts that install."
stage: "end"
---

## For you
The Mac updater never installs a docket older than the one already on the machine, even when you installed that one by hand. After a hand install, the updater says what it found and how to hand the install back to it, instead of refusing as "unmanaged" forever.

## Why now
2026-12-22, read-only on the Mac by the mac checks session: the owner installed a2926043 by hand with `scripts/mac/install.sh`, while the published receipt still names generation 67 (6ee38e4a), an ancestor. The updater has no managed current install yet, so its first activation goes through `managed.legacy()`. Today that refuses only because the hand install changed the CLI's identity from the one `enrollment.json` recorded. If the owner re-enrolls (which records the current CLI), or the identities match, a successful build of generation 67 would activate and replace a2926043 with the older 6ee38e4a.

## Touches
Paths: scripts/managed.py, scripts/updater.py, scripts/mac/test_install.py

`Updater.check` compares a target only with a managed install's receipt (`target.generation <= installed.generation`). `managed.legacy()` checks the CLI identity, the app's `DocketCommit` and the probe, but never compares the target with the installed revision.

- Refuse a target whose commit is not a descendant of the installed revision (the app's `DocketCommit`, or the CLI probe's `revision`), naming both commits.
- Report a hand install that no longer matches enrollment as its own state, with the command that hands it back to the updater, instead of a generic unmanaged failure on every retry.

## Leaves alone
Managed-to-managed upgrades by generation; enrollment consent and revocation (docket-2ht.4); the build PATH fix (docket-e7x.4).

## How to check
- Tests: a legacy install at commit B and a target at A, an ancestor of B, is refused with both commits named. A target that descends from B is accepted.
- The same with the identities matching, as after a re-enroll: the refusal still holds.
- A hand install that differs from enrollment reports that state and the re-enroll command once, not a failed retry each time.

## Risk or cost
Small to medium. The ancestry check needs the target's commit history on the Mac; if it cannot be read, the updater refuses rather than guesses.

## Visual change
No
