# docket-1cb · Review a marked pull

**Authorized protected edit:** `crates/docket-core/Cargo.toml` now depends on `pulldown-cmark` 0.13 with default features off, as in window. `Cargo.lock` adds only that edge. No new package.

**For the skills coordinator:** `docket pull sent-back URL --json` adds `design_gaps: string[]` only when nonempty. Text prints one gap per line. Existing unmarked text and JSON are byte-identical in the regression test. Approval receipts and the five-key `pull show` contract are unchanged.

## Summary

Tickets: docket-1cb
Design: docket-1cb docket-q-b88ebea87bc48928 cfdf7cd5e528393a6ffed0dae7e00411cc5b85b04d76c6a66f9994dbf7427f94 Checklist on the card
Visual change: docket-1cb/one: Name the change missing a Before picture and show which other checks passed.
Visual change: docket-1cb/all: Show all missing lines and picture pairs, disable Approve and offer Send back for a fix.
Visual change: docket-1cb/ready: Show the completed checklist, pair count, screenshot viewer entry and available Approve action.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 7d24ad8f96a89e62731dcffeb216e3767e7a2958

Change | Before | After
--- | --- | ---
docket-1cb/one | ![one 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-658-before.png?raw=true) | ![one 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-658-after.png?raw=true)
docket-1cb/one | ![one 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-1198-before.png?raw=true) | ![one 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-1198-after.png?raw=true)
docket-1cb/all | ![all 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-658-before.png?raw=true) | ![all 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-658-after.png?raw=true)
docket-1cb/all | ![all 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-1198-before.png?raw=true) | ![all 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-1198-after.png?raw=true)
docket-1cb/ready | ![ready 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-658-before.png?raw=true) | ![ready 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-658-after.png?raw=true)
docket-1cb/ready | ![ready 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-1198-before.png?raw=true) | ![ready 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-1198-after.png?raw=true)

## Try it

Compare `evidence/one-658-before.png` and `evidence/one-658-after.png`. The warning-colours Before is absent; badge is complete. Check `all-1198-after.png` for all nine gaps despite the old badge screenshots. In `ready-1198-after.png` the pairs are one click away and Approve is available. Opening the viewer never approves. Only Send back records a request for a fix.

To run the real offscreen desktop fixtures, set `DOCKET_WATCH_SHOTS` to an empty absolute directory and run `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test --locked -p docket-window --lib marked_pull`. No preview service, DB, walkthrough or owner window. Synthetic data; desktop captures are 2× logical size. Base: archived 8dc1f5a sources with the same test fixture. Final rerender after test-only fixes: all six card regions unchanged; only the “read Ns ago” timer outside the card differed in three images.

## Verification and review

- Standards: reviewed the e31e288 range, separating inherited #179 and Mac fixes from this work. The first gate flagged GitHub fixture literals in a nonstandard CLI test module. Fixed with the repository's `mod tests` convention; focused boundary test and rerun passed. The existing pull decision table and its exhaustive test now cover checking and missing evidence. No suppression or guard edits.
- Spec: `docket_core::design_review::Designs::load(root)?.check(body, branch, slug, base, head)` returns marked tickets, changes, gaps and required image URLs. The window checks image availability and decodability with its existing viewer limits. Covered the #158 replay, malformed, stale and duplicate declarations, quoted examples, wrong origin and proposal reuse, two marked tickets, late results, failed image/retry and body, head, label and answer changes. The owner’s live proposal and this exact report gave 3 changes, 12 images and zero gaps. Compared every local PNG byte-for-byte against `ad39cba5c495d258f71e1d8350ac0bc80b69eb56`.
- Risk: the check runs again under the receipt locks. A changed input refuses the write and refreshes. Initially the extra fetch broke ordinary local approvals; now a checkout with no marks keeps its local path after rereading labels. Watch-only skips the check. Send back uses its own record, not a synthetic failed CI check. A notice over 4096 bytes points to the complete stored list. The guard harness reported 12 receipt cases, 441 file sets, 137 command checks, 0 discrepancies. No open critical or important findings. Human review still owns screenshot content, title scope and missing associations that neither branch nor Summary identifies.
- Spec correction for the coordinator: `docs/specs/design-approval.md` says “Existing two clicks”. Current approval is one click; retained per relay. No spec edit here.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Rust test summaries: 634 passes including the repeated platform boundary check, 0 failures. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (638 tests, 0 expectations)
Ran 10 tests in 0.254s
OK
```

`docket check` in main: valid, no errors or warnings for this ticket. `git diff --check` clean. No Mac runner used. No publication, ticket closure or merge to the integration branch by this session.

## Handoff

Commits: `8a34456` core; `b917288` checklist, locked recheck and Send back; `3b63212` merge of the requested Mac fixes through `28696d2`; `7d24ad8` test module and portable fixture. Branch `feat/docket-1cb-marked-pull-check`. Pre-existing untracked `tickets/docket-1cb.md` untouched. Scratch terminals t1xm, t1xn, t1xr, t1y9, t1yb, t1yr, t1yt, t1yy, t1z0, t1z1 exited; no running sessions left. Coordinator owns publication and close-out. If base or head moves, refresh Captured and recheck before publication.
