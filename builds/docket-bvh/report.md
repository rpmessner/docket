# docket-bvh — Round 2 fixed; gate passed

**Before:** You opened Peaks After, clicked Bars and saw Bars Before. Clicking Peaks showed Peaks Before, which was a copy of the picture already on screen. The button looked dead. **Now:** Bars shows Bars After, and Peaks takes you back to Peaks After. You stay on the same change and side. If you start on Before, you stay on Before, so copied Before pictures still look alike.

Commit `d88bb5bb5e292dfc1e3101776c6b74178129bb5c` on `fix/docket-bvh-viewer-switch-back`. Reset to integration `78a39ab` (#175 and #181), then fast-forwarded to `94f71fd` (#190). No jei merge. Three files differ against the integration merge base. Tracked tree clean; pre-existing untracked ticket untouched. No push, install, scratch windows or terminals.

## What changed

`questions/design.rs` remembers each picture's position within its change before any loads fail. `questions/design/view.rs` now looks for the same change name and position among the target option's loaded pictures. If absent it uses the first available picture. No layout, storage, approval, error-copy or card-opening changes. No new error line: the reported click succeeded but selected the wrong picture.

## Evidence

Both permanent rendered tests in `crates/docket-window/src/input_tests/design.rs` failed before the fix: the Bars After pixels were absent and Alert Before jumped to Trend. After the fix all five design input tests passed. The copied-Before test uses two different URLs serving the same PNG. It checks the actual offscreen frame after each switch for the expected After color and absence of the other, the URL and mode, for five Bars → Peaks rounds each in Single (clicked thumbnail) and Paired (View 8 images → next → Paired, re-reading questions between clicks). The second test keeps Alert Before across switches, then verifies fallback to Trend Before when Alert After fails to load. No existing assertions changed.

## Review

Compared against `076dfe7d705e64376bb0bdc80c5535571b7f2f97`, isolating the bvh commit from the requested prerequisites. Standards: no findings; private positional data only, no new state transitions or lint exceptions. Spec: reproduced and fixed the wrong destination, with fallback and no change to card entry. Risk: no bvh persistence, wire, public API, concurrency or shared config changes. No open findings. Shared Before representation and like-for-like content remain u7y. Coordinator owns publication and installed verification.

## Final gate — exit 0

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` (full log `/tmp/docket-bvh-round2-gate.txt`). `git diff --check` clean; main checkout `docket check` valid, no errors.

```text
test result: ok. 351 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.64s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (644 tests, 0 expectations)
Ran 10 tests in 0.262s
OK
```

## Try it

After installation, open an After thumbnail on a design question. Switch to the other option and back. Both clicks should show the selected option's After for that change. Repeat with View N images, advance to an After, then toggle Paired and switch options. The same pair should remain selected. Native GPUI; no browser preview, database seed or walkthrough recording.

---

# Round 1 investigation (superseded; earlier gate failure only)

**Copied Before reproduces the appearance of a dead button, not a lost click.** In Single, opening Peaks After and clicking Bars changed the chart to Before. Clicking Peaks selected Peaks Before, not the previously viewed Peaks After. Both Before URLs returned the same `base.png` bytes. The URL changed on all 20 clicks (five Bars → Peaks rounds at 658 and 1198, no reload); the Before chart stayed the same. `questions/design/view.rs:305–316` selects the first loaded picture per option. This is consistent with u7y issue 2; it does not establish what happened on the owner's installed pre-181 binary. I tested the merged build below, not that binary. Please pin its install SHA if investigating further.

Pixel detail: the offscreen chart-color coordinates and RGB values matched across Before switches (21,400 sampled pixels at 658; 9,898 at 1198, below y=250). They differed from the initial After. A stricter whole lower-frame equality check failed: a follow-up crop found 2,588 differing pixels at 658 and 723 at 1198. The PNG inputs, not the whole rendered frames, were identical.

## Distinct Before controls

Temporary GPUI rendered test in `crates/docket-window/src/input_tests/design.rs`, with real button-center clicks. Cartesian product:

- 658×900 and 1198×900
- Review options → Trend/peaks-after.png, or View 8 images
- Single or Paired
- no reload, or touch the scratch question's mtime, re-read via `store.list()`, install via `model.set_questions`, refresh evidence and redraw before every option click (not native watcher timing).

16 cases × five Bars → Peaks rounds = **160/160 correct**. After every click the selected URL was Trend/bars-before or Trend/peaks-before as appropriate, the mode was correct, and offscreen pixels below y=140 showed only the expected marker (>500 pink pixels for Bars or >500 green for Peaks, other marker ≤500). No pick recorded. The reload did not trigger a silent rejection. `cargo test -p docket-window --locked switch_back_probe -- --nocapture`: 1 passed in 128.82s. No speculative fix or error line added.

## Branch and review against 076dfe7d705e64376bb0bdc80c5535571b7f2f97

Only prerequisite merges: e37ddd2ada41f002259d8675908163818e51551e (h46), b957fcf5f3182d124f306cffbfba7040d0132d5e (jei). No reset, no bvh commits. Temporary probes removed; `git diff HEAD` empty. No clean-base test commit: origin integration 78a39ab has the incompatible two-argument `steps/rich.rs` call to three-argument `Viewer::screenshots`, owned by coordinator. Pre-existing untracked ticket untouched. No scratch terminals or desktop windows.

- Standards: no bvh findings. Resolved `viewer.rs` merge conflict retaining both styled error and no-pair fallback; `git diff --check` clean.
- Spec: no dropped switch; no-failure reporting path. Important open gate failure below, coordinator handling on #182. Shared Before, pair semantics and formatting outside bvh.
- Risk: no bvh changes to persistence, APIs, concurrency or approval. No claim about a changed question's contents or a native watcher race.

## Gate — blocked, exit 101

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` on b957fcf, probes removed. `docket check` valid, no errors. Full log `/tmp/docket-bvh-gate.txt`.

```text
input_tests::design::design_card_at_both_widths
crates/docket-window/src/input_tests/design.rs:229:9
assertion `left == right` failed
  left: 153.5px
 right: 119.5px
test result: FAILED. 351 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass `-p docket-window --lib`
```

Close wraps below → after combining h46 and jei. No layout change or weakened assertion. Remaining gate stages not verified. No preview or walkthrough: no user-facing change.
