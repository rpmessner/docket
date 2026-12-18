---
id: docket-3tw
title: "Linked repo: keep picture evidence on the machine"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-uh3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 337."
---

## For you
For a linked repo, picture evidence can stay on the machine: before and after pictures and design choices are stored locally, shown in Docket and never uploaded.

## Why now
Owner request (relayed by mac/t28, 2026-12-17), D4 of the linked code repo split.

## Touches
Where evidence and design option images are stored and read for linked repos (instead of the pr-assets branch); the window's picture viewer and the design question card.

## Leaves alone
Repos without a link keep pr-assets.

## How to check
- Pictures and design choices for a linked repo show in Docket and nothing is uploaded.
- Missing pictures still block approval.

## Risk or cost
Medium: evidence paths are shared by publish, the question card and approval.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 on close: message mac/t2d (work_mac skills coordinator); it releases sk-rsl and sk-w5j (relayed by mac/t28).
- 2026-12-17 user: work_mac check docket-3tw-check2 at 39c13b27: local_evidence passes (3); check.sh --full fails only on the updater test and two colour tests fixed by pull request 335. Later commits da02f31d (format) and 0b9b5847 (publish documents) change no code.
