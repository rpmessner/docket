# Narrow Home, round 3

Captured: c72a6777afddbd01ef5d70e2817fb93f30c1bd00 38fd80b1e8b4f411f6cd613beb90dabf40f80492

Merged `origin/main` after #682, #685, and #686 without conflicts or a rebase. The branch keeps stage times and the narrow Home layout. Nothing was pushed.

## What to try

Open the [new pairs](evidence/manifest.json). At 1276 × 692, [the outage view](evidence/outage-after-r3-c72a6777.png) shows four approved tickets with no rank badges. [The healthy view](evidence/healthy-after-r3-c72a6777.png) shows the numbered order. The 1600 × 1000 wide pair and the folded outage warning strip are pixel-identical before and after. All six pictures used the same release profile, theme, fictional data, and isolated Herdr and forge fixtures in private Sway.

In [the new Building picture](evidence/extra/building-r3-c72a6777.png), the full `Building · 2 min` status fits under the title and Finishing up stays on one line. No other extra needed a new capture. No scratch window remains.

## Checks

All 21 Home tests passed. The full gate passed formatting and stopped on Rust 1.101 Clippy. Workspace Clippy with `--keep-going` found the same eight lint locations on pristine main and on the merge head, with no new findings.

The no-desktop build, cargo-deny, lint floor, text guard, and Python suites passed on the final head. One Mac test was skipped. The first workspace run hit a disk quota in `/tmp`. A private `TMPDIR` under `/var/tmp` resolved it: 2,803 tests passed on the #682 merge head, and 2,804 passed after #685.

On final head `38fd80b1`, `cargo test --workspace --locked --no-fail-fast` ran all targets with a private `TMPDIR` and the existing `XDG_DATA_HOME`. Totals: **2,804 passed, 7 failed, 0 ignored**. All seven failures were in `docket-cli`'s `slots::window::tests`, and a focused rerun on pristine `c72a6777` failed the same seven tests at the same assertions. The coordinator filed the baseline failure as `docket-b0g`: since #686 the slot reader checks `connect.lock`, and these tests do not isolate `XDG_DATA_HOME`, so the live Foreman trial receives the grants. The branch does not change that code. Logs: `/var/tmp/docket-boo17-build-private/workspace-all-r3-c72a6777.log` and `/var/tmp/docket-boo17-build-private/base-slot-tests-c72a6777.log`. The private `TMPDIR` was removed.
