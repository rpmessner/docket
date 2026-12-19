---
id: docket-sh3.3
title: "Agents push and open pull requests but cannot merge"
type: task
status: open
priority: 2
parent: docket-sh3
blocked_by: ["docket-sh3.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: null
close_reason: null
---

## For you
Agents use their own GitHub token that can push branches and open pull requests; only the owner token can merge, and branch protection on the integration branches enforces it. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
GitHub tokens and branch protection (owner actions, asked first), gh auth for the agent user, the merge routine.
## Leaves alone
The merge guard rules.
## How to check
gh pr merge from an agent shell fails for lack of permission; the owner merge routine still works.
## Risk or cost
Medium: a wrong setting blocks merges or lets agents merge.
## Visual change
No
