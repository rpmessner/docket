# docket-8i6.4 — Initiative coordinator line

## Summary

I recommend **follows**. The selected initiative has one action in the familiar footer, and the board and Work approvals identify who covers it. **Stacked** keeps the repo coordinator within reach, at the cost of 46 more pixels and two Focus buttons when both coordinators are live. A third option would change styling without offering another useful choice of targets.

Mockups only. Both options use the same coverage labels. Select the epic to find Start beside its name; fallback never becomes the initiative's Focus target. No new chat. No product change, routing, labels or records to merge. Throwaway commits `71baaaaed874acdd6ac0f0cac2bcdefd78091fb2`, `04902331c52bb3b5f437db92fa38a32692d3e51e`. Terminal `t2cx` compiled and exited 0. No interactive sessions or windows left open.

## Evidence

Folder: `~/dev/utils/docket-initline-round/.pi/design/docket-8i6.4/`. Each change below shows **today** (shared before), **follows**, **stacked**, in that order. Verified all 12 files byte-for-byte against the coordinator's `pr-assets` commit.

### line-658 — Live · Focus

Work approvals shows the same live coverage as the selected Search archived projects footer. Stacked also offers repo Focus.

Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-658/today-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-658/follows-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-658/stacked-658.png?raw=true

### line-1198 — Ended · Resume coordinator

The highlighted import initiative ended five minutes ago. The repo covers it. The approval on the right belongs to a different, live initiative.

Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-1198/today-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-1198/follows-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/line-1198/stacked-1198.png?raw=true

### coverage-658 — No initiative coordinator · Start

Review notifications is covered by the repo coordinator. Start belongs to this epic, not the repo. Board rows show all four states.

Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-658/today-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-658/follows-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-658/stacked-658.png?raw=true

### coverage-1198 — Conflict · Repo covers it

Two coordinators claim the release-check initiative. Its line explains how to recover instead of offering ambiguous Focus. The stacked Focus is explicitly for the repo.

Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-1198/today-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-1198/follows-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e73aaa52aa45103e7f290d844ad26d61ef0878d0/docket-8i6.4/coverage-1198/stacked-1198.png?raw=true

## Verification

- Real GPUI offscreen windows, 1×, `Request::Shot` inside the `capture_motion` guard. Scratch Herdr stub, one repo chat, six active epics with five tickets each, two long epic titles, a 160-character title in the data and `docket-dnc.37.17` visible in Work approvals. Line windows fit one full proposal; board windows are 800 px tall.
- Inspected every final PNG at full size. GPUI bounds assertions checked status → action → stalled → build indicator ordering where present, title above summary, board chips inside each tile and the approval chip inside its row, rows above the footer. At 658 the widest conflict chip ends at x=309 before counts at x=339; Start ends at x=292 before stalled at x=302. No visible overlap, clipping or overflow in these captures.
- Final focused gate: `ROUND_OUT=$PWD/.pi/final-check CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib initline` → 1 passed, 0 failed, 612 filtered out. Repeat render matched all 12 PNGs exactly. `git diff --check` clean. Main checkout `docket check` → valid, no errors, unrelated warning `docket-lqi.14: claimed, nothing running`.

## Review notes

Against `ce55984ce362691a0f1a5d536718399997d6301d`:

- **Standards — ready.** Test-only fixture and render hooks under `crates/docket-window/src/`; theme colors and bundled Lucide icons. No protected changes or suppression. No new state machine: static states only.
- **Spec — ready for the design pick.** Fixed short proposal copy, fifth-only active count, terminal addresses, ambiguous coverage and conflict wording. Both options cover all four selected states across the agreed four changes. No outstanding Critical or Important findings for the pictures.
- **Risk.** No persistence, wire, public API, shared config or concurrency change. Fixture selection is thread-local. Not a production layout or verification of arbitrary selections. The 90-character title wraps on the board; it was not selected in the narrow footer. The real build should test that case, starting and failure, picker and board transitions, keyboard use and real launch/resume after the owner picks. No real coordinator started or product gate run.
- **UX critique.** Major composition/visibility issue fixed: the initial flexible footer let stalled cover text. Reserved the text/action group. Minor density and affordance issues fixed: moved the chip beside the epic name (proximity), removed its button-like outline and separated stacked rows by 6 px. Recovery now states who covers a conflict and which label to remove. Hierarchy and typography: no further issues in the captured windows. Color: text plus state-specific tint; sampled badge contrast 5.15:1–8.41:1. Brand lens skipped: no mood, voice or tokens document. Interaction heuristics beyond visible status and recovery await the real build.

Remaining: owner choice, then a separate implementation. Do not publish or merge this prototype.
