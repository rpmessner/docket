---
id: docket-nwi.61
title: "A build whose agent died still counts as running and holds a slot"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: ["docket-aig"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #597 (1ddeb1ae): a build whose agent died and left a bare shell reads as Dead, stops counting as running and frees its slot; the stalled list names it."
kind: break_fix
stage: "end"
---

## For you
A build whose agent has died stops counting as running. Docket lists it as stalled, with the reason, so the coordinator recovers it.

## Why now
On 2026-12-25, after a reboot, docket said 6 builds were running in all projects. Only 3 had an agent working. The other 3 were terminals restored as bare shell prompts, and four tickets waited for a slot behind them. Docket's stalled list did not name any of the 3, and the coordinator still listed one as building.

## Touches
- How docket reads a build terminal's state
- The running count, the slot count, the Building column and the stalled list, which all use that reading

## Leaves alone
- Builds that run as a plain program and never report an agent status: they must still count as running
- A build that has only just started and has not reported yet
- Retiring, restarting or closing terminals: docket only reports

## How to check
Start a scratch build, end its agent so the terminal drops to a shell prompt, and leave the terminal open. The running count drops by one and the ticket shows as stalled with a reason. Repeat with a build that is a plain long-running program: it still counts as running.

## Risk or cost
If the check is too eager, a healthy build looks dead and its slot goes to another build, so more builds run than the limit allows. When docket cannot tell, it should keep today's reading.

## Visual change
No

## Details
- Cause: `Terminal::build` in `crates/docket-core/src/herdr.rs` maps `done`/`idle`, `blocked` and `error`, and everything else to `Turn::Building`. A missing status falls into that last arm, so a bare shell reads as building.
- `Terminal::foreground_agent` and `recoverable_shell` in the same file already tell a bare shell from a busy program, for coordinator and chat roles.
- Decide with the slot rules whether a dead build gives its slot back at once or only after the coordinator confirms. A build whose agent ended but whose publish step is running on the coordinator's side was one of the 3.
- Related: docket-aig rethinks what "stalled" means.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
