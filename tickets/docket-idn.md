---
id: docket-idn
title: "repo request says what happens next and can report its status"
type: task
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "repo request says what happens next; repo status reports none, Requested, Added, Declined or Withdrawn without writing; ui state lists pending requests; tests and gate pass."
---

From the first real use, 2026-12-13 (we_go_next_dev): `docket repo request` exits 0 and prints only 'Requested'. The coordinator could not tell what the owner will see or how to check later, and the coordinator of docket could not confirm from `docket ui state` that the window was showing the request.

## Acceptance
- [ ] request prints one more line: the owner sees 'Review <name>' in the docket window's repo row; check with docket repo status.
- [ ] `docket repo status [--json]` in the checkout: Requested, Added (in config), Declined, Withdrawn or none, read from the request record and the config.
- [ ] `docket ui state` includes pending requests (path, prefix, tickets, requester) so a coordinator can verify the window has them without a capture.
- [ ] Tests; --skill onboarding section updated.
