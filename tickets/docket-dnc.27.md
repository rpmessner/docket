---
id: docket-dnc.27
title: "Answer notices reach the asking terminal only some of the time"
type: bug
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
close_reason: "merged in PR #42; answers since then reached the coordinator terminal as notices, resting and mid-turn"
---

## What happened
2026-12-13: Ryan answered five questions in the window between 17:21 and 17:30 UTC, all asked by terminal t1 (a Claude Code coordinator). Only one notice arrived at t1: docket-q-68df0813e603dcf5 at 17:24, while t1 was mid-turn. The other four (17:21, 17:26 twice, 17:30) never arrived, whether t1 was working or idle. All five answers were written correctly.

## Acceptance
- [ ] The cause is reproduced with a scratch asker terminal, not guessed
- [ ] An answer, a request for evidence and a reopen each reach an idle asker and a busy asker
- [ ] A failed notice is visible somewhere (interaction log or the card), never silent, and never blocks the answer
