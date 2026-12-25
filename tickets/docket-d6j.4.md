---
id: docket-d6j.4
title: "Which stages can a project turn off, and where can it add its own steps?"
type: decision
status: closed
priority: 2
parent: docket-d6j
blocked_by: ["docket-d6j.1"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-24
closed: 2026-12-25
close_reason: "Resolved: the owner answered docket-q-f818da014e51328f with \"yes to all\" on 2026-12-25; the resolution is in this ticket's notes."
---

## For you
You decide which build stages are optional, what makes each one run, and the fixed points where a project can add a step.

## Why now
Part of planning full project settings (docket-d6j). Round 1 (docket-q-7cdecb79205f96d9) settled what the settings cover; this question is still open.

## Touches
Planning only: a recorded answer on this ticket.

## Leaves alone
All code, and every project's current settings.

## How to check
The owner's answer is in the notes and the map links to it.

## Risk or cost
Planning time only.

## Visual change
No

## Details
## Question
Round 1 settled on turning stages on or off, rules for when each runs, and custom steps at fixed points, with no free-form editor. Open: which stages are optional, the trigger for each, the fixed points, what a custom step may run and what a failed step does to the build.

## Notes
- 2026-12-25 user: Resolution (docket-q-f818da014e51328f, "yes to all", 2026-12-25): 1) Optional stages: design, review (with correct), try it, waiting for Approve, install. Select, prepare, build, publish, integrate and close-out always run. 2) At least one automatic check must pass before a pull request opens; the project chooses which. 3) Skipping review for visual changes is a separate switch, off by default. 4) Each optional stage runs always, never, or only for changes matching the risky-change checklist. 5) A skipped stage is logged as "skipped by settings". 6) Custom steps are commands at two points: before the pull request opens and after the merge; more points and agent steps later if needed. 7) A failed step before the pull request sends the build back; a failed step after the merge keeps the merge, leaves the ticket open and tells the owner. 8) Every custom step has a time limit; running out counts as failure.
- 2026-12-25 user: [instruction 8767c492fddd] Close docket-d6j.4 only: the owner answered docket-q-f818da014e51328f with "yes to all" and the resolution is in this ticket notes. Leave docket-d6j.5, .6 and .7 open; their questions are still unanswered.
- 2026-12-25 user: [instruction 8767c492fddd acting] docket-q-f818da014e51328f answered "yes to all"; resolution in notes
- 2026-12-25 user: [instruction 8767c492fddd done] docket show docket-d6j.4: status closed
