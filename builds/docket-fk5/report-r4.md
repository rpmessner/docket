## Summary

Start coordinator → exit 2 rejecting `--pair` alone → retry once without it → confirm the repo coordinator in Herdr → show Focus and a quiet chat notice. A later paired start clears the notice. Other failures show the diagnostic instead of usage, preserving the global, fresh, focus and initiative compatibility messages.

Tickets: docket-fk5
Design: docket-fk5 docket-q-ff38f8772775fd80 6ebbfc9a4ec2d63850bfb17538bc48c500d52a62cc2442eea93d4a6b9079c62a Retry
Visual change: docket-fk5/footer-658: Focus and a muted second line: “Chat not started: update coordinator-start for paired sessions.”
Visual change: docket-fk5/footer-1198: The same notice beneath the wide coordinator row.
Visual change: docket-fk5/other-failure-658: Start coordinator stays available above the launcher's diagnostic.

## Try it

From the build worktree, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked old_launcher`. Open the three `*-after.png` files in `builds/docket-fk5/evidence/` in the main checkout. Look for Focus and the muted notice at both widths, and the red `--focus` diagnostic in the failure case. Native offscreen GPUI with stubs; no browser preview, database, walkthrough or recording applies.

## Evidence

Captured: fae1dbf11a7fc3f64827c135b66e17a4bda5e866 40fe2616f7c27f65b87fddd1a0134965ee808486

- Recaptured all six `Request::Shot` PNGs listed in `builds/docket-fk5/evidence/manifest.json`. Before: archived final tip with only the fixture added, asserting the usage line. After: merged sources, same stubs and dimensions. The six final images match r3 byte for byte. Both messages fit without clipping or overlap.
- 9 focused tests passed. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 628 passed, 0 failed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (1060 tests, 0 expectations)`; Python suites 10 and 23 tests OK. Main `docket check` valid with unrelated ticket warnings. Clean worktree and diff check.

## Merge Danger

**Door:** two-way

**Blast Radius:** local

Final integration tip merged without conflicts. No changes to the four reviewed feature files since r3. No push or PR from the build.

## Review notes

- Standards: no open findings. The link machine still gates launches. The conditional notice wrapper only applies to the repo row.
- Spec: verified the two-call retry, one-call unrelated failure, wording and clearing on paired success. First after capture reused baseline output with a shared Cargo target. Discarded those results, cleaned `docket-window`, rebuilt and recaptured. Ran the full gate again with `FK5_SHOTS` pointing at a fresh directory and compared all three gate renders byte for byte with the corrected after images. Use separate targets for archived baselines in future.
- Risk: no persistence, public API, wire, config or concurrency changes. Scoped launch and focus tests passed. No open findings.
- Not verified: live Mac and real launchers, by design. No child terminals or scratch windows opened. Coordinator owns publication.
