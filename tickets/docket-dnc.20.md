---
id: docket-dnc.20
title: "Interaction log: agents can see and drive the window"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.8"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PRs #29 and #30: log, state, shot, events --summary and send; coordinator read back Ryan's real session on 2026-12-13 and he confirmed it matched"
---

## What to build
Ryan, 2026-12-13: "we should add facilities so that my interactions can be read by you and you can 'see' how the interactions are working; kind of like just analytics for agents". He approved all three parts, including agents driving the window.

1. **Interaction log.** The running window appends one JSON line per event to a file in the local state folder ($XDG_STATE_HOME/docket/, not git): every docket-fsm transition (state, event, next state), the target (repo, ticket id, epic), pointer-level actions summarised (click, scroll, zoom, drag end), window size changes, clicks that hit nothing, events the machine refused, and slow moments (a reload or frame over a stated threshold). Timestamps on every line. The file rotates at a stated size. Nothing outside docket's own window is recorded: no key text, no other apps, nothing sent anywhere.
2. **Ask the window.** `docket ui state` prints the running window's current screen, repo, selection, scroll and zoom as JSON. `docket ui shot <path>` has the window render itself to a PNG at that path, including when it is hidden or covered. `docket ui events [--since <time>] [--follow]` reads the log.
3. **Drive the window.** `docket ui send <event> [args]` delivers the same events a click produces (switch repo, show board/graph/questions, select a ticket, next/previous epic, zoom, reset view), so an agent can navigate without pointer input and can replay a recorded session.

The transport between the command and the running window is the builder's choice (a Unix socket in the runtime folder is the obvious one); with no window running, each command says so and exits non-zero.

## Acceptance
- [ ] A scripted session (send events, then read state and the log) passes without a display, as a Rust test
- [ ] Every screen-changing action in the window appears in the log, shown by a test that walks the navigation table
- [ ] A click on empty space and a refused event are both recorded
- [ ] `docket ui shot` output matches what is on screen for the board and the graph
- [ ] Help for the new commands (the walking help test covers them); `docket --skill` gains a short section on watching and driving the window
- [ ] The coordinator reads back a real session of Ryan's and describes it to him accurately
