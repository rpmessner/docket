---
id: docket-do0
title: "check --all reports files in declared legacy folders as errors"
type: bug
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

From the we_go_next_dev coordinator, 2026-12-13: on an onboarded repo whose docket.toml declares legacy document folders under [docs], `docket check --all` reports the files there as errors, so valid is always false.

## Acceptance
- [ ] Reproduce with a scratch repo: docket.toml with a [docs] legacy entry and one file in that folder.
- [ ] Files under a declared legacy folder are not errors in check or check --all; say in the output how many were skipped as legacy.
- [ ] A file outside both allowed and legacy folders is still reported.
- [ ] Spec line for what legacy means; tests.
