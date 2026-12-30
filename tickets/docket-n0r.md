---
id: docket-n0r
title: "Project settings, part one: approvals and stages"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-d6j"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-28
close_reason: "All tickets closed"
---

## For you
Each project gets its own settings screen, where you choose when it waits for you and which stages its builds go through. Production, Personal and Prototyping become starting points you can change.

## Why now
The three project types differ in only a few ways and none of it can be adjusted. You asked for full project settings instead.

## Touches
- Docket's rules, command line and window
- Linked work in skills (how builds run), dotfiles (the guards) and foreman (the runner)

## Leaves alone
- Checks, notices, cleanup, releases, undo and branch settings, which come in parts two and three
- How any project works today, until you confirm moving it over

## How to check
Change a setting on a real project, start a ticket, and see the build do what "What will happen" said.

## Risk or cost
It changes the rules that decide what merges without you. Every project's answers are compared before and after, and each one moves only when you confirm.

## Visual change
Yes

## Details
Goal: spec decisions 1-16, 35-50 and the part-one share of 51-55.

Non-goals: decisions 17-34 (parts two and three), except that the screen shows what happens today for them, without controls.

Acceptance: spec checks 1 to 6 and 11. Ask-first boundaries: as listed in the spec.

Waits across repositories are recorded on each ticket. No real project follows settings before "Move projects over".

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-27 user: [instruction a91ab4f74f0b] The owner asked why builds look stalled. Three have had no next step for hours; please take them up now, or record a hold saying what each waits for. (1) docket-n0r.7 and docket-n0r.9 reported at 12:12 and 12:28 that only the zbus advisory blocked their gate. docket-geg fixed it on main at 12:33 (PR 635), but neither terminal has had the promised merge round. PRs 632 and 633 now conflict with main. (2) docket-n0r.8 merged the new main locally and stopped without running its final gate or writing a round 2 report, so it is waiting for a message. (3) Process gap: when a build waits on another ticket, please record that as a hold on the ticket, so its close wakes the build. Also, docket-nwi.67 is waiting for its merge round after PR 640.
- 2026-12-27 user: [instruction a91ab4f74f0b acting] tip-merge for n0r.7 and n0r.9; holds on n0r.8 and nwi.67 naming the PRs they wait on
- 2026-12-27 user: [instruction a91ab4f74f0b done] merge rounds sent to t8p1 (n0r.7) and t8mm (n0r.9), both working; holds on n0r.8 (waits on #642) and nwi.67 (waits on #640)
