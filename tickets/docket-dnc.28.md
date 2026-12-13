---
id: docket-dnc.28
title: "Timeline: one-commit tickets measure idleness from their last note or created date"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #46; Ryan: 'look good' on the dotfiles Timeline order"
---

## What to build
Ryan accepted question docket-q-28d705f75f3e63b8 (2026-12-13): on the Timeline, a ticket whose file has a single commit measures idleness from its last note, or from its created date when it has no note, instead of from that commit. The row keeps its one-commit mark. On dotfiles most tickets showed 1d idle although weeks old, because their files were first committed on 2026-12-12.

## Acceptance
- [ ] A one-commit ticket with a note is idle since that note; without a note, since created
- [ ] Tickets with two or more commits are unchanged
- [ ] Ordering (longest idle first), the idle bar and the Idle / Age column all use the same value
- [ ] `docket ages` either reports the same fallback as a separate field or documents that the window alone applies it; the raw last_commit fact is never altered
- [ ] On dotfiles the weeks-old tickets sort above the day-old ones
