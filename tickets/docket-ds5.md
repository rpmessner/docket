---
id: docket-ds5
title: "The window always knows its coordinator, and offers to start one only when none exists"
type: feature
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "The window derives a connection state per repo from a live Herdr read, shows the coordinator, offers Use this one when several sessions qualify and Start only when Herdr is readable and no agent session exists; merged in pull request 86. First real launch remains the owner's."
---

Owner request 2026-12-13: when docket cannot reach a coordinator there should be a way to launch one from inside docket; and docket must never pretend a running coordinator does not exist (foreman did: connections broke easily and it lost sight of a live session). 'Work with Herdr as tightly as you can to ensure that either we connect the Herdr agent with docket, and only show a launch coordinator button if one really does not exist.'

## What the owner sees, per repo
- Connected: the coordinator's terminal, found from Herdr, shown by name on the repo (hover or status line). No action offered.
- A session exists but docket cannot tell which is the coordinator (several agent sessions in the main checkout, or one that is not labelled): list them and offer 'Use this one'. Choosing writes the role=coordinator label on that Herdr terminal through hc, so the choice lives in Herdr and survives a docket restart. Never offer Launch here.
- A coordinator exists but a send failed or is uncertain: say so with the cause (docket-b1n wording). Never offer Launch here.
- None: no agent session of any kind in the repo's main checkout, checked against Herdr at that moment. Only then show 'Start coordinator'.

## Acceptance
- [ ] The four states above are one declared table derived from live Herdr reads; the config address is a last-resort hint, verified live before it is trusted, and a stale one is reported, not used.
- [ ] Herdr is re-read on a short interval and before every send and before showing Start, so a session started outside docket is picked up without a restart.
- [ ] 'Start coordinator' runs a configured command for that repo and does nothing else: docket owns no launch logic (house rule: Herdr runs, docket records; the launcher is the skills repo's one-command start, sk-d3m). Default command comes from config; the button is hidden with a plain note when no command is configured.
- [ ] After Start, docket waits for the new terminal to appear in Herdr with the label, then sends the one catch-up wake-up. If it does not appear in time it says so and does not start a second one.
- [ ] Starting is never automatic: only the owner's click.
- [ ] If Herdr itself is not reachable, say that; do not claim there is no coordinator.
- [ ] The edit to the README's 'Launch a coordinator' section.

## Notes
- 2026-12-13 user: 2026-12-13 launcher contract from the skills coordinator (sk-d3m, merged as skills pull request 31): ~/dev/utils/skills/skills/dispatch/scripts/coordinator-start [--focus] <repo-path>; resolves to the main checkout, starts claude via hc with role=coordinator; stdout '<repo>: started at <addr>' or '<repo>: already running at <addr>', exit 0 for both; exit 1 with a reason on stderr and nothing started. Gaps: it only recognises labelled coordinators (an unlabelled session would get a second one: docket's own no-session check must gate the button); never run from a non-terminal parent; no real launch tried yet. Probe against a scratch repo first.
