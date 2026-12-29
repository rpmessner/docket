---
id: docket-n0r.1
title: "One place answers which rules apply, and why"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #602: one function answers which rules apply, and why; docket repo rules shows it"
stage: "end"
---

## For you
Nothing changes for you yet. Docket works out what applies to a ticket or pull request in one place, and can say why.

## Why now
The rules are spread over docket, skills, the guards and the runner. Settings can only be trusted if every tool reads one answer.

## Touches
- Docket's merge rules, which move behind one function
- A command that gives the answer and the reasons as data

## Leaves alone
- Every project's current answers
- The types and files they are set in

## How to check
Run the saved set of recorded pull requests through docket: every answer matches today's.

## Risk or cost
A slip here changes what merges without you, so today's answers are saved first and compared.

## Visual change
No

## Details
Decisions 4, 8, 10, 45.

Produces: the answer other tools read. Given a project, a ticket and optionally a pull request, it returns each stage and approval that applies, with the rule that decided it.

- [ ] The baseline is saved from today's code before any change: verdicts, and the stages a visual and a non-visual ticket go through, for every tracked project
- [ ] The three templates give the same answers as today's three types
- [ ] A fact that does not exist yet at a stage is not treated as "can't tell"; a file that can't be read counts as a match
- [ ] A table of settings, ticket and pull request against expected answer covers every setting

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
