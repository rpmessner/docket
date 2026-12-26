## Summary

Tickets: docket-1ph.7
Design: Specified: the owner described the look

On 2026-12-20 the owner rejected the Needs you tab from #451 ("remedy NOW, it ruins the entire interface"); this restores the six tabs he had before.

Undoes the window part of #451 (docket-d9w). `crates/` is byte-for-byte the tree at 0bf78d23, the tip just before #451 merged. #451's ticket and build records stay.

```diff
 decisions pane, local project
-  Needs you 7 •
-    Open · Done · Saved · Dismissed      By kind · By age
-    All kinds · Pull requests · Questions · Your steps · Go approvals · To read
+  Inbox · Questions · Your steps · Pull requests · Work approvals · Answered
   Results   (unchanged; shows only while a review waits)
```

Whether to then combine only Inbox and Work approvals, as first asked, is still open: docket-q-e1f97ff75b8895c3.

## Try it

After merge and relaunch: the local decisions pane shows Inbox, Questions, Your steps, Pull requests, Work approvals and Answered again, each working as it did this morning.

## Evidence

Made-up data, the window's offscreen renderer, using #451's capture fixture (`input_tests::needs_you` with `DOCKET_NEEDS_YOU_SHOTS`). Before renders c22fcdb2 (Needs you). After renders this branch's head with only that test file and its seed helper added in a scratch copy, so the fixture is identical. Wide and compact open Inbox; the third pair opens Answered.

Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 bda2d60bc8c53b8ce9474ec72593710d143ae6c0

| Before | After |
| --- | --- |
| ![wide dark, Needs you](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/wide-dark/before.png?raw=true) | ![wide dark, six tabs](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/wide-dark/after.png?raw=true) |
| ![compact light, Needs you](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/compact-light/before.png?raw=true) | ![compact light, six tabs](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/compact-light/after.png?raw=true) |
| ![Done, dark](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/done-dark/before.png?raw=true) | ![Answered, dark](https://github.com/rpmessner/docket/blob/a48f4cbdb0306ae5f29141306781f04460d216cf/docket-1ph.7/done-dark/after.png?raw=true) |

- `git diff 0bf78d23 HEAD -- crates` is empty.
- The full gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed at a8a93c16 (docket-m5x's final gate, recorded in its gates.json). `git diff a8a93c16 HEAD -- crates scripts Cargo.toml Cargo.lock` is empty, so this branch runs exactly that code. A fresh gate on this head under heavy load failed two window tests: `pulls::images::tests::sixteen_pictures` (a timing assert, 4.88 s serial loading) and `input_tests::list_header::list_header_shows_quiet_legend_and_inline_search_hints` (list_header.rs:209). Both passed on the identical code at a8a93c16. Reruns alone are in progress; results will be added here.

## Merge Danger

**Door:** two-way

**Blast Radius:** decisions pane

It brings back code that ran until this afternoon. Builds that merged c22fcdb2 merge this too, and visual ones retake their captures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
