---
id: docket-boo
title: "Home: what's building, on deck and blocked"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-aig","docket-aub"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-29
close_reason: "All children closed; owner accepted Home on 2026-12-30. README on main already describes Home replacing the Board; nothing more changed for a reader."
---

## For you
Docket's first tab becomes Home. For one project or all of them, it shows what's stuck, being built, being finished, on deck and blocked, with a reason for each, and how every epic and standalone ticket is doing. It replaces the Board.

## Why now
You asked for a home page that answers what's building, on deck and blocked. Today you have to ask in chat whether work has stalled, and views disagree about the same ticket.

## Touches
- How docket works out a ticket's state
- List, Graph, Timeline, open tickets and the footer: their words and marks
- The Board, which goes away
- One small linked change in skills

## Leaves alone
- How docket picks the next build
- How holds, claims and build stages are decided
- The Decisions tabs

## How to check
Use Home for a working day. It should tell you whether work has stalled, and on what, without asking in chat.

## Risk or cost
Every view changes its words at once, and the Board goes with no switch back. The Board stays until Home works.

## Visual change
Yes

## Details
Goal, non-goals, decisions, acceptance checks and ask-first boundaries are in the spec.

Three parts, in order: one state for every ticket; Home; added facts. The skills ticket is linked as a blocker of "Tests running" on Home.

Spec: docket `docs/specs/home.md`. Design pack: docket `docs/specs/home.design.md`. Both approved in docket-q-db6e47c0565b684f; this breakdown in docket-q-0ef0f70a6ef8a409. Mockup: layout B, picked in docket-q-60d972c9905a2085.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: [instruction 746eb8fa7536] Owner, 2026-12-26: "we can start using gpt/google models in pi builds again, try not to use the top tier models for builds unless we absolutely need it". For all docket builds from now on, not only this epic: launch on Pi with Sol, Luna for mechanical chores, or a Google model below its top tier, instead of pinning claude: models. Use Astra, Opus, Fable or the top Google model only when a build truly needs one, and log why. Claude Code stays the fallback when these are limited. Leave running builds as they are. The skills coordinator is checking and clearing old limit marks (instruction on skills sk-0kq.14). This does not approve docket-boo.
- 2026-12-26 user: [instruction 746eb8fa7536 acting] switching new docket builds to pi Sol/Luna
- 2026-12-26 user: [instruction 746eb8fa7536 done] new docket builds launch with --model openai-codex/gpt-6.2-sol (Luna for chores); running builds untouched; docket-boo not started
