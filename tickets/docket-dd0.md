---
id: docket-dd0
title: "Lighten check load: no hosted workflows; run the gate once per identical tree"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Done: hosted macOS workflow already removed on the work branch (346395ed, PR 313); skills sk-bmu merged (skills PR 159): builds record the gate once, publish and approved reuse the pass, a base move alone doesn't regate."
---

## For you
Checks for docket changes run only on the local Omarchy desktop and on work_mac, never hosted, and each change runs the full checks once at the same code instead of twice.

## Why now
Owner, 2026-12-17: "let's lighten the CI load on docket, prefer to run checks on the local omarchy and osx environments". Hosted CI is already off (macos.yml disabled). The load is the full gate running in the build and again at publish on identical code, plus rechecks on every tip move, and GitHub API calls.

## Touches
Delete .github/workflows/macos.yml (normal pull request). In skills: the dispatch publish script reuses a build's passing gate record when the tree is identical and reruns when anything changed.

## Leaves alone
The gate's content; work_mac's check routine; window polling.

## How to check
After the skills change: publishing a build whose head already passed the gate doesn't rerun it; a changed tree does. No workflow files left on the work branch or main after merge.

## Risk or cost
Small; trusting a gate record means its head and tree must match exactly.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 owner in chat: "let's lighten that too, we should only re-run checks when they fail, not just as a matter of course". Scope: the gate runs once per change, in the build. Publish, regate after a base move, and the approved/merge path reuse the last passing result and do not rerun; a rerun happens only after a failure (failed gate, failed merge test, or a conflict that needed resolving).
- 2026-12-17 user: 2026-12-17 part 1 already done: the work branch deleted .github/workflows/macos.yml in 346395ed (pull request 313, docket-lqi.27); it leaves main when the work branch merges there. Part 2 filed in skills as sk-bmu.
