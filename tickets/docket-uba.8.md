---
id: docket-uba.8
title: "Design: from idea to done"
type: decision
status: open
priority: 2
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: null
close_reason: null
---

## For you
The page we are designing from: [From idea to done](docs/specs/idea-to-done.md). It lists what is decided, what is still open and what is being assumed.

## Why now
Decisions made in chat were getting lost or guessed at.

## Touches
Only the design page. Nothing is built from this card.

## Leaves alone
The board build already running.

## How to check
Every open item on the page is settled, or the owner says it is good enough.

## Risk or cost
None. It is a bookmark.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: [instruction b227dbc6a426] From owner-chat: docs/specs/idea-to-done.md is a design page the owner asked for and owner-chat keeps up to date while they talk. Include it and docket-uba.8 in your next records commit so it is saved in git, and again when it changes. Do not build from it, split it into tickets or ask the owner about it. docket-uba.8 stays in Backlog. Who moves cards from Backlog to Ready is still being discussed with the owner and may change, so keep that rule in one place in the docket-uba.7 build.
- 2026-12-29 user: [instruction b227dbc6a426 acting] Told the docket-uba.7 builder to keep the Backlog-to-Ready rule in one place; the page and ticket go in the next records PR
- 2026-12-29 user: [instruction b227dbc6a426 done] idea-to-done.md and docket-uba.8 saved in #709; uba.7 builder told to keep the Backlog-to-Ready rule in one place
- 2026-12-29 user: [instruction 583214b21b9a] From owner-chat: please move docket-uba.8 back to Backlog so it stops being offered build slots. The owner agreed in chat that this card is only a bookmark for the design page and nothing is built from it. Owner-chat told them about the 04:54Z Go and that the card would go back to Backlog; they did not object, and did not separately confirm the click was a mistake.
- 2026-12-29 user: [instruction 583214b21b9a acting] Moving docket-uba.8 to Backlog
- 2026-12-29 user: [instruction 583214b21b9a paused] docket refuses: only the owner can park marked work; filed owner step docket-s-2d5a791bc047ac28
- 2026-12-29 user: [instruction de6961a68c60] From owner-chat: please withdraw step docket-s-2d5a791bc047ac28. The owner should not have to click through this; owner-chat already told them there is nothing for them to do. Leave docket-uba.8 as it is, do not start it and let its slot offers lapse. Make sure the docket-uba.7 move puts docket-uba.8 in Backlog rather than Ready, despite its Go: it is only a bookmark for the design page.
- 2026-12-30 user: [instruction de6961a68c60 acting] Withdrew step docket-s-2d5a791bc047ac28; told the docket-uba.7 builder the move puts docket-uba.8 in Backlog and decision tickets never get Ready or a slot
- 2026-12-30 user: [instruction d48158f657ac] From owner-chat: docs/specs/idea-to-done.md changed again. The owner settled how designs are brought to them and when cards appear. Please include it in your next records commit. Nothing to build from it yet.
- 2026-12-30 user: [instruction d48158f657ac acting] docs/specs/idea-to-done.md staged in records branch chore/records-2026-12-30c
- 2026-12-30 user: [instruction d48158f657ac done] idea-to-done.md and its pictures merged in #711 (363dadd8)
- 2026-12-30 user: [instruction de6961a68c60 done] after the v5 migration docket-uba.8 has no Ready move (stays Backlog); ready --json is empty
