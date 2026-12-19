---
id: docket-ahd
title: "Agent-user undo test reads the real machine's processes"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 391."
stage: "end"
---

## For you
`scripts/test_agent_user.py` (UndoTests, dry run) fails whenever the real `agent` user has any process running, for example after logging in as agent for gh. It then breaks every build's gate. The test should stub the process listing instead of reading the live system.
## Why now
2026-12-19: the owner's gh setup as the agent user left a bash shell, dbus-daemon and gnome-keyring running, and the gate failed on the integration tip (cb517707 onward).
## Touches
scripts/agent_user.py process check (an injectable lister), scripts/test_agent_user.py.
## Leaves alone
The real refusal: undo still refuses while the agent user has processes.
## How to check
With a live process owned by the agent user, the test suite passes. A test where the stub reports processes still sees the refusal.
## Risk or cost
Low.
## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
