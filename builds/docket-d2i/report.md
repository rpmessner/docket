# docket-d2i

Commit `2d8aed8cef8560b3deb26a13b45926eb8e26e042` changes only decision 42 in `docs/specs/docket.md`.

In `docket-q-8180f93acef67b81`, the owner picked “Outside the tracked tree, in the local data folder, joined to tickets when read”. The options did not distinguish the Git folder from the user data folder. Decision 42 now credits the coordinator for choosing `<git common dir>/docket/`, as the handover records.

## Review against 1904e49e6443b505d673bfee2fac018b889a998f

- Standards: no findings. The text keeps the owner citation and uses role names.
- Spec: corrected the attribution. The diff contains one hunk in decision 42. No open findings.
- Risk: no changes to storage behavior, formats, APIs, configuration or concurrency.

## Checks

- `git diff --check`: passed.
- `scripts/guard-text.sh`: `text guard ok (447 tests, 0 expectations)`; boundary test 1 passed, 0 failed.
- Main checkout `docket check`: `valid: true`, `errors: []`. Warnings: stale Go marks on closed tickets docket-b1n and docket-dnc.42, deprecated `[coordinators]` setting. The hook did not require the full Rust gate.

No build work remains. Coordinator to verify and close the in-progress ticket. The pre-existing untracked ticket in the build worktree is untouched. No terminals or windows started.
