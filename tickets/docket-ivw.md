---
id: docket-ivw
title: "Other lock files use the bounded wait from docket-g33"
type: bug
status: closed
priority: 2
parent: null
blocked_by: ["docket-g33"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 378."
stage: "end"
---

## For you
Docket's other lock files stop failing at random under load. docket-g33 found that a `try_lock` on a lock file can report WouldBlock with no competing writer: a concurrent fork elsewhere in the same process briefly holds a copy of the lock descriptor until its exec. The same pattern is in onboarding (`onboarding.rs` ~137), sent-back pulls (`pull/sent_back.rs` ~128), the receipt store (`pull/receipt/store.rs` ~473 and ~572) and blockers (`repository/blockers.rs` ~45, shared lock). Each moves to docket-g33's bounded-wait helper, unless a site really means "refuse if anyone holds it", which the build says per site.

## Why now
Found by docket-g33 while fixing the flaky parking test; each site can fail a command or a gate the same way.

## Touches
Those five lock sites in docket-core.

## Leaves alone
Lock file locations and formats.

## How to check
A loop under CPU load (as in docket-g33's report) shows no WouldBlock from these paths; a lock held past the bound still errors.

## Risk or cost
Small: same helper, five call sites.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
