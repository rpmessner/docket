---
id: docket-dnc.37.20
title: "Start or focus a repo's coordinator from the window"
type: feature
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Status line starts or focuses a repo's coordinator through the launcher, default launcher from PATH, global fallback named with a start for the repo's own; one state table, rendered tests and gate pass. Focus on a fallback or unlabelled coordinator needs skills sk-nda.18."
---

Owner, 2026-12-13: 'I remember asking for a way to launch the coordinator in Herdr or focus it when it already exists.' Today: the shell command coord <repo> does both. In the window, Start coordinator exists (docket-ds5) but only on the Go tab, only when the owner has set coordinator_start in his config (he has not), and there is no way to jump to a coordinator that is running.

## Acceptance
- [ ] The status line's coordinator text is a control at every state. Connected: 'Coordinator: <name>' activates it and brings that terminal to the front in Herdr. None: 'Start coordinator' starts one. Offline, Choose and Trouble keep their current meaning and controls.
- [ ] Both actions go through one configured launcher (Herdr runs, docket records: docket holds no launch or focus logic). Extend the launcher contract: docket runs it with the repo path and, for focus, a documented flag; state the contract in the README. The skills repo's coordinator-start already takes --focus: confirm its exact interface from its --help and source (read only) and match it; report any change it would need to the coordinator, do not edit that repo.
- [ ] No config needed in the common case: when coordinator_start is not set, use coordinator-start found on PATH; if none is found the control says so and names the setting. Never run through a shell.
- [ ] Focus that fails (terminal gone, Herdr offline) says so in the status line and falls back to the Start state when Herdr confirms nothing is running.
- [ ] The same control in a repo that falls back to the global coordinator says which session that is, and offers Start for a coordinator of the repo's own.
- [ ] State table extended from docket-ds5's (Connected, Choose, Trouble, None, Offline) with the Focus and Start events; rendered tests with real clicks and a recording launcher; captures at 658 and 1198. Never start or focus a real session in tests.
