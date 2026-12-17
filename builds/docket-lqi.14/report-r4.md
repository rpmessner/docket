# docket-lqi.14 — macOS swipe history

`71c937b5` translates AppKit completions; `60601f06` routes unclaimed swipes to existing local or remote history. Clean worktree on `feat/docket-lqi.14-swipe-back`. No push, PR, ticket changes, child terminals or windows.

## Try it

In Docket on the Mac, open a ticket. Swipe right with two fingers: it goes back. Swipe left: it goes forward. Start a swipe and reverse it: it stays put.

That is the only remaining owner check. No traces. Native desktop app; no browser preview or walkthrough.

## Evidence

- Observed failing tests before implementation for missing Back, cancellation, vertical starts and the window routing control. Final tests verify one Back at −1, one Forward at +1, no repeats, no travel without completion, on reversal to 0, on cancellation or without a start. Eligibility rejects disabled, imprecise, momentum, non-Began and non-horizontal input.
- Headless GPUI: the same page-sized stroke pans Graph without travelling, then travels from Timeline. Remote Back and Forward stay on the selected machine. Existing history action-replay test passed.
- Main checkout `docket check`: valid, zero errors. `git diff --check` clean. Linux gate passed. Full Darwin cross-check stopped at GPUI’s missing `shaders.metallib` on Linux. Standalone `rustc --emit metadata --target aarch64-apple-darwin` passed on final `gestures.rs` using the target GPUI, AppKit, objc2 and block2 metadata. Mac linking and physical input unverified.

## Review notes

Against `d69ef956355d983c6e7305a4ce79815f553b7ade`, in session:

- Standards: fixed disallowed `Cell` and the empty-vector assertion before rerunning the gate. AppKit stays in platform; the adapter guards one completion per native block, leaving gesture recognition to AppKit and history transitions to the existing machinery. No open findings.
- Spec: Graph and the tab strip stop their own pans before root bubble. Explicitly excluded GPUI horizontal overflow views because built-in scrolling alone does not stop propagation. Pair and detail retain their diagnostic path without a second tracker. No layout, copy or distance-based navigation. No open Critical or Important findings.
- Risk: additive platform functions only; no dependency, persistence, wire or shared config changes. `page_handler` tests cover late completion after cancellation and duplicate completion. `history_swipe` schedules on the foreground executor with a weak shell and checks machine identity before applying travel. Actual AppKit callback timing and device direction remain hardware-only checks; no further probes requested.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Platform: 43 passed; window: 593 passed. Existing CLI fixture printed missing evidence/recommendation warnings; no compile warnings. Full log in this worktree: `target/swipe-gate.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (998 tests, 0 expectations)
Ran 10 tests in 0.326s
OK
Ran 20 tests in 0.005s
OK
```
