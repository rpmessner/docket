# docket-bmw · Summary

Local pull cards now count changes and pictures on one line. Show changes opens the fixed-column checklist. With problems, the gap lines and picture reasons come first. The affected changes stay visible with full descriptions. Only passed rows collapse. Each pull URL retains its own choice across refreshes within the window. No change to approval, send-back or Retry rules.

Local All projects rows used to show the pull status, checks and title, adding an evidence panel only for picture failures. They now share the local card's summary and disclosure. Remote cards are unchanged by agreement (see below).

## Try it

From `/home/rpmessner/dev/utils/docket-prcard`, use an empty output directory:

```sh
out=$(mktemp -d)
BMW_OUT="$out" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 mise exec -- cargo test -p docket-window --lib --locked marked_pull::summary
echo "$out"
```

Open the four PNGs. Look for “Design evidence ready · 6 changes · 12 pictures” and a closed Show changes, or “Not ready · 2 of 6 changes need fixes” with reader-658 and menu-1198 shown and Show 4 passed changes below. The tests click, press Enter and Space, refresh, switch pull URLs, and retry a failed download using a fake forge. On a local marked pull in the built window, try opening Show changes and refreshing; the grid should stay open and its checks should stay aligned.

Native GPUI, offscreen only. No browser preview unit, owner, URL, database, seed, walkthrough JSON, recording or video applies. No scratch terminals or live windows started.

## Evidence

Base `36b32670b27d0f91d8d89bbf427ad718741427bb` with test fixture only; after `71050a0b915853cc90f167af65c35f80e0c2b4ba` including PR 219. Paths relative to `/home/rpmessner/dev/utils/docket/builds/docket-bmw/`:

- passed-658: `evidence/passed-658/before.png` → `evidence/passed-658/after.png`
- passed-1198: `evidence/passed-1198/before.png` → `evidence/passed-1198/after.png`
- problem-658: `evidence/problem-658/before.png` → `evidence/problem-658/after.png`
- problem-1198: `evidence/problem-1198/before.png` → `evidence/problem-1198/after.png`

Whole offscreen windows, same #158 and width per pair. Eight distinct decoded pixel hashes. 1316×2720 or 2396×2720, maximum 6,517,120 pixels. No visible overlap or clipping. Tests compare each of 18 cell centers to the corresponding heading on both widths in each open state, check text bounds against rows and ticks, and check failing-first order. The base failed all four summary assertions.

### Differences from the pick

The evidence retains 2× resolution and a 1360 logical px window height instead of the mockups' 940, so the baseline fits and there is 420 px more background before the footer. At 50% scale, ImageMagick compare -metric AE returned zero differing pixels for both the top 880 and bottom 60 px against each picked Summary. No other visible resting-state differences. The live disclosure changes to Hide with a down chevron; the static Table reference had no collapse control. As confirmed by t1fx, “open” on problem cards means only failing rows open by default, not all six. The picked gap square and gap-before-picture ordering take precedence over the brief's “exactly as today”. Retry uses the existing arrows, not a replacement cross.

## Review

Against `36b3267...HEAD`; PR 219 came from the required merge. The feature diff against the merged integration branch is seven files.

- Standards: `pulls/checklist.rs` uses an exhaustive Closed/Open × Toggle machine, separate from picture validation. No loose flag, lint exception, protected configuration or dependency change. No open findings.
- Spec: fixed an important mismatch in `pulls/checklist/grid.rs`: retryable pictures initially shared the replacement cross. Grid and picture reasons now use one sign mapping; checking/unavailable evidence isn't called passed. Added accessible cell labels and tests for missing, passed, replace and download failed. No open findings within clarified scope.
- Risk: `pulls.rs` stores disclosure state only in the window feed, keyed by URL rather than row position. The headless per_pull test proved independent choices and restoration after refresh; cards, mixed_pictures and recheck exercised existing decision and retry paths. No persistence, wire, public API, shared config or concurrency changes. No open findings.

## Not verified / Not done

Remote read-only cards previously showed approval, draft/open, branches, URL and pull details, not a design checklist. The remote payload has no checked design result or verified failure counts. Per t1fx, left those cards unchanged rather than inferring success from body text. No live GitHub, screen reader or desktop session tested. The button sets role, accessible label and expanded state; keyboard activation was exercised headlessly.

## Commits and gate

- `0ae5228370f964d563512368896bbf1057bbb318` summary, disclosure, grid, tests and spec
- `4533f74160bd1e4d7b3000620456f711045da2e0` picture signs and accessible checks
- `71050a0b915853cc90f167af65c35f80e0c2b4ba` merge integration through PR 219

`CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full output in `.pi/gate.log` in the worktree. CLI fixtures emitted missing-evidence/recommendation warnings; no compile warnings. `docket check` in main: valid, no errors, unrelated claimed-but-not-running warning for docket-4bo.13. Worktree clean. No push, PR or ticket close.

```text
test result: ok. 458 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.77s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (808 tests, 0 expectations)
Ran 10 tests in 0.239s
OK
```
