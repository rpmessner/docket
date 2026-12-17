## Summary

Start coordinator → launcher rejects only `--pair` (exit 2) → retry once without it → confirm the repo coordinator in Herdr → show Focus and a quiet chat notice. A later paired start clears the notice. Other launcher failures show the diagnostic instead of usage, preserving the existing global, fresh and focus compatibility messages.

Tickets: docket-fk5
Design: docket-fk5 docket-q-ff38f8772775fd80 6ebbfc9a4ec2d63850bfb17538bc48c500d52a62cc2442eea93d4a6b9079c62a Retry
Visual change: docket-fk5/footer-658: Focus and a muted second line: “Chat not started: update coordinator-start for paired sessions.”
Visual change: docket-fk5/footer-1198: The same notice beneath the wide coordinator row.
Visual change: docket-fk5/other-failure-658: Start coordinator stays available above the launcher's diagnostic.

## Try it

From the build worktree, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 FK5_SHOTS="$(mktemp -d)" cargo test -p docket-window --locked old_launcher` for the isolated window test. To inspect the results directly, open the three `*-after.png` files in `builds/docket-fk5/evidence/` in the main checkout. Look for Focus and the muted line at both widths, and the red `--focus` diagnostic in the failure case. Native offscreen GPUI; no browser preview, database, walkthrough or recording applies.

## Evidence

- **Before:** The regression test failed looking for the `--focus` diagnostic. Both stubs showed the usage line. **After:** 7 focused tests passed. The stub logged exactly `--pair --focus ROOT` then `--focus ROOT` for the old launcher and one call for the unrelated failure. The test also checks the later paired success.
- `builds/docket-fk5/evidence/manifest.json` lists six `Request::Shot` PNGs. All matched the pinned design blobs at `04a71546f031d0625a79e6f1e945be44e4d2e073` byte for byte. The other-failure baseline matches the 658 today image. Inspected the three after images: both messages fit without overlap or clipping.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 617 passed, 0 failed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (1037 tests, 0 expectations)`; Python suites 10 and 23 tests OK. Main `docket check`: valid, no errors, unrelated ticket warnings. Diff check and worktree clean.

Captured: d04e9625fa3cab186369748b4a7f6b909fc1b1c9 235f8c94fe92a8f12b99775f0604893fdf02d091

## Merge Danger

**Door:** two-way

**Blast Radius:** local

The coordinator approved the conditional wrapper in `view.rs` and per-root notice in `connection.rs`. Reconcile with docket-8i6.4 at integration; the coordinator row layout itself is unchanged.

## Review notes

Reviewed `d04e9625fa3cab186369748b4a7f6b909fc1b1c9...235f8c94fe92a8f12b99775f0604893fdf02d091` in session.

- Standards: fixed the first gate's disallowed methods and function length warning. The existing link machine still gates the launch effect. No open findings.
- Spec: exact wording, guarded retry, unrelated diagnostic, clearing on paired success and all three views verified. No open findings.
- Risk: no persistence, public API, shared config or wire changes. Retry stays inside one pending request and retains `--fresh`/`--expect`. Existing coordinator controls and failures passed. No open findings.
- Not verified: real launchers and live Mac sessions, by design. Only isolated stubs. No child terminals or scratch windows opened. Remaining: coordinator integration and publication.
