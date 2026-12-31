---
id: docket-uba.17.7
title: "Delete the build limit code"
type: chore
status: deferred
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.6"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: null
close_reason: null
---

## For you
The code behind build limits is deleted, along with a history file that has grown to about 700 MB.

## Why now
Once nothing uses limits, about 25,000 lines with their tests would only be there to maintain.

## Touches
- Delete slots, capacity, collision checks, slot history and their reports, commands, help text, tests and verify skills.
- Raise the command contract version and update its declared users.
- Delete the saved limits and slot history files on the machine once, when the new docket first runs.
- Update the README and mark the old limit designs as replaced.

## Leaves alone
- Run records foreman and docket use to continue after a restart.
- The stalled report, except for its lines about slots.

## How to check
- A search for slot, capacity and collision finds nothing left in use.
- docket capacity and docket slot answer unknown command.
- Every other command's saved example output is unchanged apart from removed fields.
- On a copy of real data, the first run removes only the limit and history files. Tickets and run records are identical.
- docket check passes in all projects.

## Risk or cost
Medium. Other tools read the capacity output, so the skills ticket about slots should land first.

## Visual change
No

## Details
Do not try this docket on real project folders before release. Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
