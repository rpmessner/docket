---
id: docket-1ph.4
title: "Phone inbox: read-only needs-you list in a Herdr terminal"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: ["docket-1ph.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-24
close_reason: "merged #588 as dff287d4e264a7c65d46cad04648acd7ebeb37ea"
stage: "end"
---

## For you
Open Herdr on your phone and see what needs you: Questions, Your steps and Pull requests, with details, without the desktop window.

## Why now
Phone inbox spec (docs/specs/phone-inbox.md), decisions 3, 6 and 7 and the terminal interaction table; breakdown approved in docket-q-f2b7ffa84ef5548f.

## Touches
A long-running docket program in a Herdr terminal: grouped rows with project and item identity, details, refresh, partial-read warnings, sanitized display text, and OSC 7501 status (blocked, idle, error, working). Writes show 'Owner access required'; pictured design questions show 'Review in Docket on desktop'.

## Leaves alone
Writes (the answer, step and Approve tickets), the desktop window and Herdr.

## How to check
The spec's checks for the list: the same items as the desktop window; 'Nothing needs you' only after a complete empty read; a partial read with waiting items stays blocked with a warning; with none confirmed, error, not idle; no status pulse on an unchanged refresh; selection kept by identity across redraws. Pure transition tests plus a controlled PTY covering reconnect, narrow width, long data, and compose paste plus Enter.

## Risk or cost
Medium. A design round comes first: you pick from pictures.

## Visual change
Yes

## Details
Interfaces: reads through the shared owner operations (docket-1ph.3); produces the queue, detail and review states that the write tickets add to.

## Notes
- 2026-12-20 user: 2026-12-21 coordinator: gated and ready at 0777e384 (base b6c30477), pictures and manifest in place (before: new), but publish refuses at push: docket's PR check demands a Before for every change, even a new screen. Blocked on docket-xg4.46; publish right after it merges.
- 2026-12-21 user: [instruction 5543d15976c6 stop round 3 terminal t574] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 5543d15976c6 acting] checking t574
- 2026-12-21 user: [instruction 5543d15976c6 paused] t574 state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction 5543d15976c6 done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 4805c467bcaa] resume docket-1ph.4
- 2026-12-22 user: [instruction 4805c467bcaa acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 4805c467bcaa done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction 70c0208147e8] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 70c0208147e8 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-24 user: [instruction e4270f96a0e5] Owner (2026-12-24, owner-chat): "we seem completely stalled". Covers docket-1ph.4, docket-ys4, docket-1ph.10, docket-nwi.52 and docket-nwi.53. No build is running and 6 of 6 slots are free. All five holds wait for skills sk-xr6.94 or Sol, but sk-xr6.94 (pull request 358) does not move Pi builds to Claude Code: it only records the limit when a Claude Code build hits its own. Please stop waiting on it. The owner already chose Claude Code for these builds. Skills moved sk-xr6.91 the same way last night: a Pi build in a fix round, with commits and a report, whose terminal had ended. "launch.py restart <ticket> --model claude:<model>" resumed it in its existing worktree, and it has since finished (see builds/sk-xr6.91/loop.md, 2026-12-24T02:36:28Z). Check each build is safe to move that way: its turn has ended, and commits and uncommitted work are accounted for. Then continue within slot order and the build limit, docket-1ph.4 and docket-ys4 first because other tickets wait on them. If launch.py refuses one, do not work around it: file a question or correct the hold with the actual refusal. Also recheck Sol now rather than at 20:00 UTC: its recorded limit passed at 12:06 UTC and the last check was seconds later. These builds share the Claude subscription with the coordinators, so start with two and watch usage.
- 2026-12-24 user: [instruction e4270f96a0e5 acting] checking worktrees, then restarting 1ph.4 and ys4 in Claude Code
- 2026-12-24 user: [instruction e4270f96a0e5 acting] 2026-12-24 coordinator t5cg: 1ph.4 restarted in Claude Code (claude-sonnet-5-5) in its worktree (13 commits, clean), terminal t7vj working. ys4: restart refused (existing report r5; next is fix round 6, which launch.py round runs on Pi); hold corrected with the refusal, owner choice needed. 1ph.10, nwi.52, nwi.53 next after watching usage with these two.
- 2026-12-24 user: [instruction 70c0208147e8 done] PR #588 merged 2026-12-24
- 2026-12-24 user: [instruction e4270f96a0e5 done] 1ph.4 restarted in Claude Code and merged as #588; ys4, 1ph.10 continue under instruction 1a9b25157833
