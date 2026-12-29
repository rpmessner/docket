# docket-1ph.17 · Chat focus failure: short line + info icon tooltip (build, round 4)

Branch `fix/docket-1ph.17-focus-reason`, base f0b9d14a. Commits: 5a… see below; HEAD `014e386363e77d3488a8b434eb8696b9b6edb36a` (feature commit + lint-fix commit). Not pushed.

## What changed
- `crates/docket-window/src/issue_chat.rs`
  - New `Reason { line, why }`. `Request.error` and `Chats::advance` carry it; plain `String`/`&str` convert with `From`, so open errors, `OFFLINE`, `APP_NOT_FOUND` and the far-machine path keep their single line and show no icon.
  - `Attempt` gains `Exited` and `Failed(String)`. `focus_once`: exit 1 → asks `hc get <address>`; `state == "finished"` → `Exited`, else `NotAdopted`. Other non-zero exits → `Failed(what herdr-app said)` (its `{"error": ...}` JSON, else stderr, else stdout, else "herdr-app exited with code N"). A spawn error other than not-found → `Failed(error text)`.
  - `focus_until`: timing and retry unchanged (`NotAdopted` and `Exited` retry to the deadline; `Failed` does not). At give-up the line is always "Could not bring the chat forward." and `why` is:
    - still opening: "Herdr is still opening the chat. It had not opened the terminal after 5 seconds. Wait a moment, then press Retry chat."
    - exited: "The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again."
    - Herdr error: "Herdr said: <text>. Open Herdr, then press Retry chat."
  - `control`: the line plus, when `why` is set, an `info` icon (14px, muted, wash on hover) whose tooltip is the window's `Tip`. No "Hover for why." text.
- `theme/widgets.rs` + `assets/info.svg`: `Icon::Info` (lucide, same set as the others).
- Shared test files touched: `crates/docket-window/src/input_tests/chat.rs` (one test appended at the end; no helper changed). No other shared helper touched (`pulls::tests::stub` only called).

## Tests
Red before, green after (red = they don't compile on base: no `Reason`, `Attempt::Exited` or `Failed(_)`; the render test also failed behaviourally when I made the icon never render):
- `issue_chat::tests::focus_that_times_out_while_herdr_is_still_opening_says_so`
- `issue_chat::tests::focus_of_an_exited_terminal_says_it_exited`
- `issue_chat::tests::focus_does_not_retry_a_herdr_error_and_quotes_it`
- `issue_chat::tests::a_focus_that_works_reports_nothing`
- `issue_chat::tests::focus_once_tells_an_exited_terminal_from_one_not_yet_adopted` (stub `herdr-app` + `hc`)
- `issue_chat::tests::focus_once_reports_what_herdr_said`
- `input_tests::chat::focus_failure_shows_a_short_line_and_the_reason_in_the_info_icon_tooltip` (short line, no icon without a reason, icon after the line, hover shows `Tooltip <reason>`)
Existing `focus_gives_up…`/`focus_does_not_retry_a_real_failure` were replaced by the above.

## Pictures
Real `docket ui` in a private headless Sway (own XDG dirs, made-up Harbour ticket, `launcher.json` and stub `herdr-app`/`hc`/`coordinator-start` only under the scratch fixture home), virtual-pointer click on "Chat about this", real hover for the tooltip. Before = base binary, after = head binary.
Captured: 89368c7765a66ed634f312904e5f16877807cf04 014e386363e77d3488a8b434eb8696b9b6edb36a
Manifest: `~/dev/utils/docket/builds/docket-1ph.17/evidence/manifest.json` (card-1198, card-658, still-opening-1198, herdr-error-1198, herdr-error-658; `<name>-before.png` / `<name>-after.png` beside it).
Notes: the real tooltip follows the pointer, so at 1198 it sits over the line's text and part of the footer while open (the mockups pinned it above). "Before" for still-opening and herdr-error shows the same generic line, as today. The `exited` tooltip is not pictured (not requested). Scratch Sway, docket, pointer and socket processes were stopped by recorded PID; no hc terminals other than the gate runs (t7sz failed lint, t7t3 and t7t5 passed) and one `hc run true` probe (t7sv, removed).

## Review notes
- Standards: lints (typed JSON instead of `Value`, no `Result::ok`, no lossy UTF-8, no indexing/arithmetic) fixed after the first gate failure. Fixed.
- Spec: all three reasons, short line, icon, no extra words, success shows nothing, timing/retry unchanged. One judgement: `Exited` is detected with one extra `hc get` per exit-1 attempt (every 200 ms during the 5 s wait). Cheap, but it is new process traffic; say if you'd rather probe only at give-up.
- Risk: `hc get` on a finished terminal reported `state: "finished"` in a live probe; I did not observe a chat terminal that exits mid-focus in real Herdr. Real `herdr-app` replies `{"error": ...}` JSON on exit 1 and the Herdr-error text path was exercised only with stubs. Tooltips don't show on keyboard focus or touch; the line is readable without them.
- Open: nothing.

## Gate
`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-1ph.17-focus-reason: ok` at HEAD 014e3863 (first attempt failed clippy; fixed). Recorded with the closeout command using the same single `--gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → ok at 014e3863.
