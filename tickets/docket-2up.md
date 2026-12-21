---
id: docket-2up
title: "Foreign blocker reads fail at random during a fork"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: ["docket-ivw"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 386."
stage: "end"
---

## For you
A cross-project blocker read stops failing at random. `repository/blockers.rs` reads another repo's tickets under a shared `try_lock_shared` that never waits, which is deliberate: a foreign read must not stall behind a writer. A concurrent fork in the same process can briefly hold a copy of the lock descriptor (see docket-g33 and docket-ivw), so the read can fail with no writer present. The foreign blocker then shows as unreadable. Fix it with a very short bound for shared reads (e.g. 50 ms), long enough for a fork-to-exec window but short enough that it still doesn't wait for a real writer, or show why that's wrong.

## Why now
docket-ivw moved the other lock sites to a bounded wait and left this one, on purpose, because of its never-wait comment.

## Touches
The foreign-repo read in repository/blockers.rs, and possibly a shared-lock variant of the bounded-wait helper.

## Leaves alone
Lock file locations and formats, and the never-wait-for-a-writer intent.

## How to check
A probe under spawn load shows no spurious failure of the shared read. A writer holding the lock still makes the read fail within the short bound.

## Risk or cost
Small.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
