# docket-1ph.17 · Chat focus failure: info icon, tooltip above the line (build, round 5)

Branch `fix/docket-1ph.17-focus-reason`. HEAD `781e2cf1e82b49e7de1d3b64d88206ab1bed543a`. Not pushed.

## This round
1. **Tooltip placement.** The tooltip no longer follows the pointer. A small `Failure` component in `issue_chat.rs` keeps hover state for the icon and opens the window's shared `Tip` in an absolute, deferred box above the line, left-aligned to it (`left_0`, `bottom 26px`). It uses the same hover-state plus deferred-tip pattern as `kit::Tool::tip_at`. The shared `Tip` itself is unchanged, so no new option was needed. The line and icon stay visible at both widths.
2. **Base moved.** Merged cached `origin/main`. It contains `0456d745 Merge pull request #579` (docket-nwi.58), so nothing to flag. Merge commit `1b9f4ae0`, no conflicts.

## Tests
Red before the placement fix, green after:
- `input_tests::chat::focus_failure_shows_a_short_line_and_the_reason_in_the_info_icon_tooltip` now runs at 658 and 1198. It checks the short line, no icon without a reason, the icon after the line, hover shows `Tooltip <reason>`, and the tooltip's bottom is above both the line's and the icon's top. It failed on the pointer-following tip (tip y 1123, over the line) and passes now.
- Round 4 tests unchanged and passing: `focus_that_times_out_while_herdr_is_still_opening_says_so`, `focus_of_an_exited_terminal_says_it_exited`, `focus_does_not_retry_a_herdr_error_and_quotes_it`, `a_focus_that_works_reports_nothing`, `focus_once_tells_an_exited_terminal_from_one_not_yet_adopted`, `focus_once_reports_what_herdr_said`.
- Shared test files touched this round: only `crates/docket-window/src/input_tests/chat.rs` (the same test, split into a helper `focus_failure_card`). No helper changed.

## Pictures
Real `docket ui` in a private headless Sway (own XDG dirs, made-up Harbour ticket, `launcher.json` and stub `herdr-app`/`hc`/`coordinator-start` only in the scratch fixture home), virtual-pointer click, real hover. Before = merged main `0456d745` built from `git archive`; after = head.
Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b 781e2cf1e82b49e7de1d3b64d88206ab1bed543a

Manifest: `~/dev/utils/docket/builds/docket-1ph.17/evidence/manifest.json` — five rows, `<name>-before.png` / `<name>-after.png` beside it: card-1198, card-658, still-opening-1198, herdr-error-1198, herdr-error-658. At 1198 and 658 the open tooltip now covers the Move to Backlog/Approval buttons above the line, as in the picked mockup, and leaves "Could not bring the chat forward." and the icon visible. Before pictures show today's generic line, same as before.

## Review notes
- Standards: clippy clean under the repo's lints; no new shared helper.
- Spec: line, icon and tooltip as picked; timing and retry untouched.
- Risk: hover state is keyed `"issue-chat-why"`, so two failure cards on screen at once would both open their tooltip when one icon is hovered. Not observed (one failure card shows per window view today). Tooltips still don't show on keyboard focus or touch; the line is readable alone. The exited reason and real Herdr exit behaviour remain stub-tested only, as in round 4.
- Open: nothing.

## Gate
`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-1ph.17-focus-reason: ok` at 781e2cf1 (terminal t7t7).
Recorded: `closeout.py gate docket-1ph.17 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → ok at 781e2cf1 (terminal t7td). Scratch Sway, docket, pointer and socket processes were stopped by recorded PID.
