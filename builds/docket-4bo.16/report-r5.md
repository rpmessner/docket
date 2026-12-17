# docket-4bo.16 — recapture on the frozen integration base

Captured: df8fcecd5ad17f25c8b9a8ea1dd5357318a28d94 3414d2ca21af4b428969e3a78f562bfc728a0498

Merged #274 into `feat/docket-4bo.16-far-go` without conflicts. The integration ref still pointed to the captured base after the gate. Clean worktree; nothing pushed.

**0 of 12 PNGs changed from r4.** Recaptured Go, limits and triage at 658 and 1198 through `Request::Shot` with the same `studio_mac` fixture and hover states. Before used a detached `df8fcec` worktree with only the test fixture added, removed after capture. After used the merge head above. Compared each PNG byte-for-byte with r4 and the main-checkout evidence. No files or manifest entries needed replacing.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. All 598 window tests and 20 remote integration tests passed, as did cargo-deny, lint floor, text guard and both Python suites. Log: `.pi/r5/gate.log`. `git diff --check df8fcec..HEAD` passed. Implementation, review and owner trial are in `report-r3.md`.

Separate main-checkout `docket check` exited 2 with 40 “not a document layout path” errors outside `builds/docket-4bo.16/` (for example `builds/docket-1cb/design.html`). No unrelated documents were changed.
