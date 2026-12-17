---
id: docket-b34
title: "A build stopped on your instruction is reported stalled after an hour"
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
close_reason: "Merged as pull request 308; installed and relaunched on the desktop at 7610e467 (docket hold --help lists instruction:<id>)."
---

## For you
When you stop a build ("stop docket-x"), the ticket shows as stopped by you until you say "resume docket-x", and it is never reported as stalled or shown as an empty step card in Your steps.

## Why now
Skills sk-y87 (from the skills coordinator, 2026-12-17) makes a stopped build hold its ticket with a re-scope hold (no wait target) and the reason "Stopped on the owner's instruction <id>; to continue, say "resume <ticket>" in chat". docket's stall check marks a re-scope hold stalled after an hour, along with its dependants, so every deliberate stop turns into a false alarm for coordinators. Holding on owner instead shows an empty step card.

## Touches
A distinct wait target for a hold on an owner instruction (e.g. `--waits-on instruction:<id>`), validated like other targets. The hold CLI, the stall accounting (counted as held, not stalled, with no time limit) and the window's reason line. Skills' stop path switches to the new target once it ships (skills coordinator).

## Leaves alone
Re-scope holds' one-hour rule and owner-waiting holds. No matching on reason text.

## How to check
- `docket hold X --reason "..." --waits-on instruction:<id>` is accepted; a malformed target is refused.
- Two hours later, the stall check and the Go accounting list X as held, not stalled, and its dependants are not flagged.
- The window shows X as stopped by you with the reason and no step card in Your steps.
- `docket release X` (on "resume") clears it as before.

## Risk or cost
Small; a new hold target is an addition to the record format, so older readers must tolerate it.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
