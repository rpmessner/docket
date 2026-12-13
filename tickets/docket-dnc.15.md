---
id: docket-dnc.15
title: "Verify the docket commit hook rejects a malformed ticket header"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-12
closed: 2026-12-13
close_reason: "All seven documents tests passed, including the real pre-commit hook in a temporary Git repo."
---

## Notes
- 2026-12-13 user: The fixture caught the old hook returning a different diagnostic. With the new hook Git refuses status: broken with the output of docket check, then commits the repaired ticket.
