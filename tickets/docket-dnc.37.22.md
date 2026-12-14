---
id: docket-dnc.37.22
title: "The window says when a repo's coordinator ended, and offers to bring it back"
type: feature
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["sk-s2q"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Status line shows Coordinator ended with Resume and Start a new one, keeps the global fallback, notifies once; two-line resume reply parsed; launcher child finds the running docket first on PATH; stale focus error clears; table, rendered tests and gate pass."
---

2026-12-13: the We Go Next and GW2 coordinators ended by hang-up 14 seconds apart (exit 129, reason killed). The window silently changed both repos to 'Coordinator: t1 (global)' and their approvals went to the global coordinator; the owner learned it from chat. Skills ticket sk-s2q probes the cause and makes coordinator-start resume the last session by default.

## Acceptance
- [ ] When the session docket last knew as a repo's coordinator is finished in Herdr, the status line says so ('Coordinator ended', with when) and does not present the fallback as if nothing happened; the fallback is still named.
- [ ] One action brings it back through the launcher (Herdr runs, docket records: no resume logic in docket). Uses whatever sk-s2q settles as the launcher's resume behaviour.
- [ ] A notice to the owner once per ended coordinator, not per poll, and none when the owner replaced it.
- [ ] Extends the coordinator link table from docket-dnc.37.20 (an Ended observation); rendered tests with a recording launcher; captures at 658 and 1198.

## Notes
- 2026-12-13 user: Launcher contract from skills pull request 58 (sk-s2q), 2026-12-13: with no live coordinator, coordinator-start resumes the repo's last coordinator when it ended by hang-up (exit 129/143) and prints two stdout lines: '<repo>: last coordinator <addr> ended by hang-up at <time>' then '<repo>: resumed <addr> at <new addr>'. A fresh start prints its usual single line. --fresh forces a new session. Cause found by their probe: closing the coordinator's pane or its own space ends it with 129/killed. Added scope: (a) the Start parser from docket-dnc.37.20 accepts this two-line reply and takes the NEW address; today it accepts one line only, so a resume would show as a failure; (b) when the last coordinator ended by hang-up the control offers 'Resume coordinator' as the main action and 'Start a new one' (launcher --fresh) as the secondary, so a session closed on purpose is not brought back by surprise.
