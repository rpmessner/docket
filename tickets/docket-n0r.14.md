---
id: docket-n0r.14
title: "pull show refuses a merge when review applies at the pull request but the build skipped it as risky"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "pull show refuses a merge when a risky review skip applies at the pull request; merged in #630"
stage: "end"
---

## For you
The merge check that every guard reads (`docket pull show --json`) refuses a merge when the build skipped review because its change looked safe, but at the pull request docket's rules say review applies (the change turned out risky). The merge guard then needs only that one verdict.

## Why now
The dotfiles coordinator asked (dot-3fl, from skills sk-04s.10). skills' `closeout.py approved` refuses this case once sk-04s.10 merges; a hand-run `gh pr merge` would still get through, because the guard reads only pull show's verdict and the pinned head. No project follows settings yet (docket-n0r.10), so nothing is exposed today; it must be in place before projects move over.

## Touches
- `docket pull show`: when the review row of the rules answer at the pull request applies and the build's stage log shows review skipped as risky, the verdict is not approved and `reason` names it. The JSON keeps its six keys (version, pull, head, approved, reason, approved_at), per docket-n0r.3.
- The same rule as sk-04s.10's `closeout.py approved` refusal, including whether the owner's Approve at the pinned head overrides it: match skills exactly and say which in the PR.
- verify-merge cases for the new refusal.

## Leaves alone
- Approval carry-forward and `settings_allowed`
- `docket repo rules` output

## How to check
Tests: refused when review applies at the pull request and was skipped as risky; passes when review ran, or doesn't apply; an unreadable rules answer or stage log refuses. `verify-merge` passes.

## Risk or cost
Merge policy: one-way for anything merged under the wrong verdict. Covered by verify-merge.

## Visual change
No

## Notes
- 2026-12-26 user: Reviewed (pass). Publish waits for docket-cfm (flaky gate_locks test fix); publish gates: gate.sh, verify-merge unittest, verify-merge.py.
