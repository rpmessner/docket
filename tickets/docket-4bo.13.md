---
id: docket-4bo.13
title: "Remote slice 6: far coordinators (choose, start, focus, resume)"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: ["docket-4bo.14"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-16
close_reason: "Owner trial 2026-12-17 (step docket-s-1c9aa4c7261ee838): Start on work_mac from this window connected the far coordinator. The far tab's layout differs from the local tab; filed as docket-21m."
---

Slice 6 (R13, R13a). Launch a far coordinator headless on the far machine returning a verified address; Focus shows its terminal in this Herdr; no fallback launch on Focus failure; the window never starts the far Herdr. Needs launcher support in the skills repo: report what, the coordinator asks skills. Acceptance: tested with a fake Herdr; owner trial.

## Notes
- 2026-12-14 user: Owner trial 2026-12-14: Start on work_mac refused. Cause (checked read-only on work_mac): the far docket runs ~/.claude/skills/dispatch/scripts/coordinator-start --headless --json; that script does not exist on work_mac. Its skills checkout is on a local branch (adopt/local-work-2026-12-14) that predates the launcher. Not a docket defect, but the refusal text should name the missing launcher.
- 2026-12-14 user: From the skills coordinator: installing skills on a machine = clone, then python3 scripts/link.py (dry run) and --apply in the main checkout; coordinator-start came in skills pull request 77. The local branch on work_mac is the owner's adoption work (docket-e7x): keep it, use main beside it in a worktree, discard nothing. Step text correction: the coordinator line is at the top of the far screen under the machine strip, not on Work approvals.
