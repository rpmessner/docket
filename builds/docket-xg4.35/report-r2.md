# Fitted pull request cards

## Changed

Per-project and All projects cards keep 12 px padding and end after their own content. Copy number sits in the header: beside the project label in the per-project list, and before the status in All projects. Hovering a card or tabbing to Copy number reveals it without moving the title. Enter copies the ticket number without opening the card. The PR actions, list order, and expanded reader are unchanged.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 270aa62a8fe949f9f692c04f73e98f243d0c5ce2

Ten native `before.png` / `after.png` pairs are in [evidence/compare](evidence/compare/): both lists, at 658 and 1198 px, in both themes, plus `per-repo-658-light-hover` and `all-projects-658-dark-hover`. The fixture shows the waiting card with its blocker note, the sent-back receipt, and the other-target card without an action row. All 20 PNGs have the expected dimensions. ImageMagick reported zero differing pixels against the approved Fitted screenshots in all ten PR-card crops (`620x720+19+183` at 658; `551x780+628+141` at 1198). The crops exclude unrelated window chrome.

The rendered regression test went red on the brief's tip: 41.5 px below the blocker note at 658, not 12. It also measured 33.5 px before the combined header, not 12. The transparent Copy number control was still a layout child. With the control in the header, both measured distances are 12 px. The tests also check other-target cards, the Pictures control, painted visibility at rest/hover/focus, long-title bounds and delivery to the clipboard.

`timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window input_tests::pull_buttons::fitted:: -- --nocapture`: 5 passed. The wider PR-button run passed 31 tests before the integration merge; the recorded workspace gate covers the merged head. Main-checkout `docket check`: `valid: true`, no errors, existing warnings.

## Review notes

- **Standards: ready.** The first gate caught two test-only issues. `270aa62a` uses GPUI bounds to measure the border and terminates the fixture closure with a semicolon. No remaining Critical or Important findings, lint exceptions or new state handling. Unrelated integration changes were not reviewed as part of this ticket.
- **Spec: ready.** The waiting card's darker Approve action still leads; the note now reads as part of that action group (law of proximity). Card heights follow content, with the existing gaps between cards. Copy number stays clear of the title and status. Its outline remains subtle on the dark hovered All projects card, as in the approved image; a higher-contrast focus outline would be separate design work. No live forge action was exercised.
- **Risk: not required.** No persistence, wire format, public API, shared config or concurrency changes.

## Try it

After the coordinator relaunches the native build, open **Pull requests** for a project, then switch to **All projects**. Hover a card linked to a ticket, or press Tab until **Copy number** appears in the header. Press Enter and paste into a text field to see the ticket number. Check that the card ends just below its last line, even when the next card is taller or shorter.

This is a native window; the brief calls for no browser checks. No preview unit, URL, browser seed, walkthrough or recording. All scratch Wayland windows closed. No child agent sessions. Command terminals finished: `t3m1`, `t3m3`, `t3m5`, `t3m6`, `t3m9`, `t3mc`, `t3md`, `t3mg`, `t3mk`, `t3mp`, `t3mq`, `t3mv`, `t3mx`, `t3mz`, `t3n2`, `t3n3`, `t3nc`, `t3nd`, `t3nf`, `t3p0`.

## Final gate

Branch `feat/docket-xg4.35-pr-card-fitted` is clean at `270aa62a8fe949f9f692c04f73e98f243d0c5ce2`. Product commit `0e712e09`; integration merge `5ab11e03`; test lint fix `270aa62a`. No push, PR, or install performed by this build.

From the main checkout, the passing invocation was:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate-timeout 3500 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0). Output: `check_gate docket-xg4.35: ok` and `gates feat/docket-xg4.35-pr-card-fitted: ok`. [gates.json](gates.json) pins both commits. The unchanged gate command first hit closeout's 1800-second inner limit after a 1264-second slot wait and timed out during the window suite, with all five Fitted tests already green. The passing rerun increased only the closeout timeout, not the workload or slot limit.
