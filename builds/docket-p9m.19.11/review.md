# Review: docket-p9m.19.11 (late launch-failed after edits)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-p9m.19.11/report.md`, head `defc1f74ba8616c36b5bc89222fb22a066336c24`.

Accepted.
- **Guard:** `launch-failed` refuses when the worktree is dirty or past its base, names the worktree, and keeps the claim. Nothing new runs under the lock.
- **Formal check:** it requires exclusion, and gap 2 is out of the known gaps. Three seeded mutations were caught.
- **Gates:** 60 CLI tests and both gates passed.

Sibling docket-p9m.19.10 edits the same SKILL.md and collision_model.rs; publish merges main, so the second to publish takes a small merge. Publish.
