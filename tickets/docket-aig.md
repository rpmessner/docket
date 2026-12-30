---
id: docket-aig
title: "Spec: rethink what 'stalled' means and show the queue separately"
type: task
status: closed
priority: 3
parent: null
blocked_by: ["fm-0v5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-29
close_reason: "stale"
---

## For you
"Stalled" means one clear thing everywhere in docket, and the queue is shown separately from stuck work. You can tell at a glance what is stuck and needs someone, what is just waiting its turn, and what is waiting on you, with the same numbers in the window and the command line.

## Why now
Owner, 2026-12-19: "that sounds like it is confusingly defined". Today the window's red "N stalled" counts only real problems (nothing working on it, turn ended not closed out, build blocked or error, usage limit, gate stuck, rescope hold over an hour), while `docket stalled --json` lists every open Go ticket with a reason, including waiting for a slot, blocked by another ticket, held, asked and building. Reading the command's list as "stalled" gave about 90 tickets when 2 were stuck. Starts after the new foreman runner is done (fm-0v5), since the runner changes who notices and acts on stuck work.

## Touches
Spec first (tight-spec): the names and grouping of these states, the footer count, the command's name and output, Work approvals' "Stuck · nobody on it" section, and the README.

## Leaves alone
How each state is detected (docket-core's accounting), until the spec says otherwise.

## How to check
Settled by the spec. At minimum: the window count and the command's default output agree; waiting-for-slot and blocked tickets never appear under a "stalled" label; the queue length is visible somewhere on its own.

## Risk or cost
Small to medium: naming and presentation, plus readers of the JSON in skills.

## Visual change
Yes

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
