# docket-2tn: parked (partial)

Merged integration tip `87e8c8a9b6f5daa20a41e661927cf232ca594e51` at `c9df9262c313c6b7c7eb7de602c69cdb5573230e`. The conflict resolution keeps the tip’s Review desk structure. Waiting reviews count in the project and Decisions totals, not in the Review desk badge. The worktree is clean.

Captured all ten proposal pairs in `.pi/design/docket-2tn/`. The coordinator published them at `pr-assets` commit `4135533b` for `docket-q-2a9885254948f5f9`. The native captures showed 2 in the aggregate badges while waiting, 1 after Accept, and the Results badge clearing. The ordinary question remained open.

## Review notes

- **Standards:** The merge does not restore the deleted tab strip or add new review logic. `git diff --check` and `docket check` passed.
- **Spec:** The original counts still work in the captured layouts. The owner rejected the Review desk and Results tab-bar layout, not the counts. The current pictures are not approved for publication.
- **Risk:** No new persistence, wire format, public API, shared config, or concurrency changes in the Counted diff.

No final gate ran on this head, and the evidence manifest was not changed. No preview or Try it is running. Build and capture terminals `t5dz`, `t5f2`, `t5f3`, `t5f5`, `t5f7` exited. No push or PR from this build.

Resume after `docket-1ph.9` lands: merge the designated tip, verify the counts on the redesigned desk, then obtain fresh visual approval before the manifest and final gate.
