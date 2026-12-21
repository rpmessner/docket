## Summary

Start coordinator → exit 2 rejecting `--pair` alone → retry once without it → confirm the repo coordinator in Herdr → show Focus and a quiet chat notice. A later paired start clears the notice. Other failures show the diagnostic instead of usage, preserving the global, fresh, focus and initiative compatibility messages.

Tickets: docket-fk5
Design: docket-fk5 docket-q-ff38f8772775fd80 6ebbfc9a4ec2d63850bfb17538bc48c500d52a62cc2442eea93d4a6b9079c62a Retry
Visual change: docket-fk5/footer-658: Focus and a muted second line: “Chat not started: update coordinator-start for paired sessions.”
Visual change: docket-fk5/footer-1198: The same notice beneath the wide coordinator row.
Visual change: docket-fk5/other-failure-658: Start coordinator stays available above the launcher's diagnostic.

## Try it

From the build worktree, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked old_launcher`. Open the three `*-after.png` files under `builds/docket-fk5/evidence/` in the main checkout. Check for Focus and the muted notice at both widths, and the red `--focus` diagnostic in the failure case. Native offscreen GPUI with stub launchers; no web preview, database, walkthrough or recording applies.

## Evidence

Captured: d8deab898ad90c9a92047a3cac6eb2ad682a84e4 ed80a042cda1a1a5becc6bbf8e01823eb0f5f6f9

- Replaced all six `Request::Shot` captures listed in `builds/docket-fk5/evidence/manifest.json`. Before: archived #292 integration sources with only the test fixture added; asserted usage in all three states. After: merged build, same stub and dimensions. All six bottom 90px strips match the corresponding approved design-round pixels exactly. The full windows now include #292's coverage indicators. Both messages fit without clipping or overlap.
- 9 focused tests passed, including scoped start/resume/pinned focus and the old launcher call counts, diagnostic and clearing test. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 626 passed, 0 failed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (1053 tests, 0 expectations)`; Python suites 10 and 23 tests OK. Main `docket check`: valid, no errors, unrelated ticket warnings. Diff check and worktree clean.

## Merge Danger

**Door:** two-way

**Blast Radius:** local

Merged #292 at the requested tip d8deab89 into 235f8c94, resolving `connection.rs` and `connection/start.rs`. Integration subsequently advanced to 4f03548b (#290 Mac alerts); that later change is not in this capture or gate.

## Review notes

- Standards: no open findings. Existing link machine gates launches; the notice wrapper only applies to the repo row.
- Spec: all three states recaptured on d8deab89. Exact copy, one retry, unrelated failure and later paired start verified. No open findings.
- Risk: scoped launches retain `--scope`, their own pending/error state and exact confirmation checks. They never enter the pair retry. No persistence, public API, wire or shared config changes. No open findings.
- Not verified: real launcher or live Mac behavior, per brief. No child terminals or scratch windows opened. Publication remains with the coordinator.
