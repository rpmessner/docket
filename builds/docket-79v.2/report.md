# docket-79v.2 · design round only

[One-page proposal](spec.md) · [Design pack](plan.md). I recommend **group** because it puts the quoted requests together for a quick check before a build starts. **Inline** keeps the existing single Approved total. A separate choice remains: immediate pickup or a visible 30-second wait. Today’s 15-second refresh is not a guaranteed delay.

Throwaway commit `ecdb91d8b31ceff887971d231523b91ac9c3e9bd` against `c97e4ad283d778c0daca5cf33da11e0f904546dd`. Five files under `crates/docket-window/src/`, test code only. No command, store, real approval, push or PR. No child terminals or scratch windows. No product trial.

## Pictures

Folder: `~/dev/utils/docket-ownrequestround/.pi/design/docket-79v.2/`. Each change has a separate today baseline, then group and inline. All six local blobs matched coordinator pin `2452355524c460b219f659d1bb5a2f122f6b2ff6` via `git hash-object` and `git rev-parse`.

### own-request-658

Today — base ledger, 30 ordinary approvals.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-658/today.png?raw=true

group → own-request-658 — Started from your message above Approved.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-658/group.png?raw=true

inline → own-request-658 — from your message inside Approved.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-658/inline.png?raw=true

### own-request-1198

Today — base ledger beside Board.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-1198/today.png?raw=true

group → own-request-1198 — separate group beside Board.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-1198/group.png?raw=true

inline → own-request-1198 — marked rows beside Board.
Image: https://github.com/rpmessner/docket/blob/2452355524c460b219f659d1bb5a2f122f6b2ff6/docket-79v.2/own-request-1198/inline.png?raw=true

## Capture and critique

`DOCKET_REQUEST_SHOTS=<fresh absolute folder> CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked --lib request_round`: 1 passed. GPUI offscreen `Request::Shot` with `capture_motion` set and cleared; scale 1, height 1420. Scratch repositories only. Six epics, 30 original approvals, 160-character title, 90-character epic, docket-dnc.37.17, four quotes of 8–40 words. One building with disabled Undo and reason. One undone outside counts: 3 + 26 or 29. Repeated capture after the test-state refactor was byte-identical.

Inspected all six at full size. RGB scan of the three 32px Undo bands in each option found at least 14px of clear space to text at 658 and 19px at 1198. Last ID clearance above the lower frame in today/group/inline order: 269/5/47px at 658, 312/48/90px at 1198. Long quote wraps to three lines in every option. No overlaps, cut glyphs or overlays. Ordinary collapsed titles keep the base ellipsis.

- Composition and density, minor, fixed: the button left a blank line under short titles. With the law of proximity, title and quote now share one column with a 4px gap. Status aligns beneath Undo.
- Hierarchy and typography, minor, fixed: 14px titles distinguish the 12.5px quote; metadata stays secondary.
- Colour and affordance: no open findings. Theme identity cyan (11:1 against background), bundled message icon and words identify origin, independent of yellow Building. Existing desktop Undo control, disabled plus explicit lock reason. Brand lens skipped: no mood, voice or tokens document.
- Heuristic review of the pictured flow: no remaining visible issue. The short correction window is a policy risk, not solved by layout. No interaction claim for static controls.

## Standards

Fixed the first gate’s disallowed Cell and long ledger function by isolating the test view and using a per-panel fixture setting. No lint exceptions. No open findings.

## Spec

Both options and widths match the brief. Build lock, receipt and delay question follow the coordinator clarification. No open findings. Real implementation and guard enforcement excluded.

## Risk

The mock panel path is `cfg(test)` and off by default. Existing `input_tests::ledger::ledger_groups` passed; all six rerenders matched. No production persistence, API, role, merge, wire or shared configuration change. Before a real build, agree the guard with dotfiles, confirm `sk-rep`, update strict readers for the proposed source and test the claim/Undo race. TLC checked the proposal only: 13 states, 22 steps, no invariant failure. No Critical or Important findings remain on any axis.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Log `.pi/design/final-gate.log`: Rust test summaries 950 passed, 0 failed (577 window); advisories, bans, licenses and sources OK; text guard OK (958 tests, 0 expectations); Python 10 + 3 OK. `git diff --check` clean. Main checkout `docket check`: valid, 0 errors, 46 existing warnings. Working tree clean. Remaining: owner choice and a separate build, not publication of this branch.
