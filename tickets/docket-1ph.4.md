---
id: docket-1ph.4
title: "Phone inbox: read-only needs-you list in a Herdr terminal"
type: feature
status: open
priority: 2
parent: docket-1ph
blocked_by: ["docket-1ph.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: null
close_reason: null
stage: "correct"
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
