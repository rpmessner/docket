---
id: docket-nwi.55
title: "Slots: an approved ticket left at stage end after retire --keep never gets a build slot"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #571 as a89164d8894307280b209ebf25f571b492782e76"
stage: "end"
---

## For you
A ticket whose earlier build was retired with `--keep` gets a build slot again once it's ready, like any other approved ticket, so its coordinator can restart it.

## Why now
Foreman coordinator t5cj, 2026-12-23: fm-0v5.23 is approved, open, not held, with no open pull request, step or question, and `docket ready --go --json` shows pickup `unclaimed`. `docket capacity --json` shows free 8, `next` [], `granted` [] and `excluded.unclaimed` 1: the ticket has no slot ask, so no grant ever comes, and `launch.py go --self` refuses for lack of one. Its loop record is at stage `end` from an earlier `closeout.py retire --keep` (the build stopped to wait on sk-xr6.86, now merged). dispatch's launch.md says docket queues `new` builds automatically; here it doesn't.

## Touches
Whatever turns an unclaimed Go ticket into a slot ask (the capacity reader and ranker, `crates/docket-core/src/slots/`, and the notifier in `crates/docket-core/src/remote/notify.rs`), and how they treat a ticket whose stage is `end` but which is open again.

## Leaves alone
Retire itself, and closed tickets: a closed ticket at `end` stays out of the queue.

## How to check
- A CLI test: a Go ticket, open, with stage `end` after a kept retire, gets a `build` ask and then a grant when a slot is free.
- `docket capacity --json` no longer counts it under `excluded.unclaimed` with nothing waiting.
- If stage `end` is meant to keep it out, the fix is instead a supported way to queue it again (a command, with the refusal naming it), and the test covers that.

## Risk or cost
Small to moderate: the slot queue is shared by every repo, so run verify-slots.

## Visual change
No

## Notes
- 2026-12-23 user: 2026-12-23 from foreman t5cj: with fm-0v5.28 retired (no foreman build, free 8), launch.py go fm-0v5.23 --self still refuses 'no slot granted for new'; capacity next [], granted [], excluded.unclaimed 1. docket hold --waits-on docket-nwi.55 is refused as 'This hold is a slot wait', so a coordinator can't even record the wait. Cover that refusal too: either queue the ticket or let the hold name the bug.
- 2026-12-23 user: 2026-12-23: docket-c9s.6 shows the same case: its design round retired (loop at end), owner pick made, open and Go, and docket lists it as unclaimed with no slot ask. Use it as a second real example.
