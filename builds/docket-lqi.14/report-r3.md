# docket-lqi.14 — partial M11, paired diagnostic ready

Per t1fx, no translation yet. Keep the ticket open. `cb12807` adds the AppKit tracker probe; `9a8001e` adds the paired prompt, formatter and replay tests. Clean worktree on `feat/docket-lqi.14-swipe-nav`. No push, window, Mac contact or child terminals.

## Why the six lines cannot settle navigation

`detail` expects one direct `P?B[CS]*[EX]` per prompt. Back shows `PBCE` then another `PBC…`, so `back-phases` is the first failed check, not a navigation verdict. The script displays native/GPUI+momentum in separate columns. The plus is not a time boundary: we cannot tell whether momentum intervened between those runs. Each column collapses repeats and `*` hides everything after seven runs.

- `11` means Swipe between pages on and direction inverted; `01` confirms off is observable. Native P/B/C/S/E/X mean possible begin, began, changed, stationary, ended, cancelled. GPUI S/M/E mean started, moved, ended. GPUI alone loses native cancellation and momentum. `-` means absent.
- `x` is signed cumulative peak:net, `y` net vertical pixels, excluding momentum. Forward `624:624` is positive. Both Back `-758:-182` and reversal `-587:-11` lost substantial negative travel. Replayed two synthetic streams through `swipe_detail.judge`: put +576 after the first lift versus before it, following -758. Both reproduced the exact Back row, including `y-38 b51/51 h+0` and `phases`. We cannot infer a reversal at the first lift or count physical gestures. M11 forbids guessing a distance cutoff.
- `b` counts nonzero direct samples reaching bubble / captured. Graph `144/144` bubbled just like free space. Bubble alone cannot assign ownership or prove a pan. `h+0` means unchanged history position across each prompt, not zero events.

## Try it

Coordinator: run the macOS build on the candidate first. Owner only, from the updated checkout on the Mac:

```sh
python3 -B scripts/mac/run.py pair
```

Follow the prompts in the isolated demo. With two-finger Swipe between pages on, make one brisk Back beside the tabs over empty space. Wait two seconds, return to the terminal and press Return. In the same spot start Back and reverse before lifting. Wait two seconds and press Return again. No navigation expected. Restore the original setting and send the last two lines even on FAIL.

1. `back … | reverse …` separates attempts. Each half shows setting/inversion, then ordered native phases with the sign of each GPUI X delta (no suffix for zero), `m` for momentum and `@N` for tracker start. Adjacent identical tokens collapse without truncation. `N:…=value` gives that tracker's physical phases with signs of changes in AppKit gesture amount, then its final amount at isComplete: -1 or 1 for a page, 0 for return to origin, `?` if completion was not observed. `X` is physical cancellation. `untracked` means no tracker started. AppKit may take over delivery after Began, so native phases can stop early.
2. `RESULT: PASS` means both samples produced completed tracker records with stable visits and enabled settings, not that their outcomes differ or navigation works. FAIL names the first sample and issue, e.g. `reverse-pending` for an unfinished tracker.

## Evidence and review

Against `8cc5b271ede83050559e3d2d737efe80f75e5e5e`:

- Standards: fixed the Clippy test-module failure before rerunning the gate. No outstanding findings. Safe AppKit calls stay in platform. No new package version; the Mac window directly uses already locked block2 0.6.2.
- Spec: diagnostic scope ready. Rust tests cover start eligibility and separate physical end vs final completion. Python replays cover signed reversal, momentum boundaries, overlapping IDs, missing completion, malformed input and Return separation. No change to ordinary navigation or the existing detail verdict. Full M11 still needs hardware evidence, exclusive scroller routing, translation and all five navigation tests including no replay.
- Risk: no persistence, public API or wire changes. Only the paired trace opts into asynchronous tracking on enabled, precise, direct Began, with room for one page either way. Callbacks retain only time and ID, not window state. Tracking can affect delivery inside the probe. [AppKit tracking contract](https://developer.apple.com/documentation/appkit/nsevent/trackswipeevent(options:dampenamountthresholdmin:max:usinghandler:)). No open Critical or Important findings for the diagnostic.
- Darwin `cargo check` blocked in GPUI by missing `shaders.metallib` on Linux. Standalone `rustc --emit metadata` for the final gestures.rs against aarch64-apple-darwin GPUI, objc2, AppKit and block2 metadata passed. Mac linking and runtime unverified.
- `git diff --check` clean. Main checkout `docket check`: valid, no errors, unrelated warnings.

Final `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. 40 platform and 592 window unit tests passed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (991 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
Ran 17 tests in 0.004s
OK
```
