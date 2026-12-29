# docket-1ph.10: Resolve the main merge

Merged `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` into the published branch tip `1122c20e6f368c714c3b06cdab743c310fe9e2fb`. The clean merge commit is `11632ec02b35341e9e7d85beef113b62888e236b`. Nothing pushed.

Resolved conflicts in `crates/docket-window/src/connection.rs`, `src/view.rs`, and `src/input_tests/wake/resume.rs`. The project tab keeps main's **Stalled** marker alongside the delivery `!`. The footer keeps main's layout, route-label warnings, and stale-address diagnostics. The delivery warning and current coordinator-choice wording still appear. Review desk placement, count, and retry behavior did not need manual changes.

## Evidence

Captured: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 11632ec02b35341e9e7d85beef113b62888e236b

- Rebuilt both revisions and replaced all 14 PNGs in [the manifest](evidence/manifest.json). The made-up Atlas fixture used private headless Sway and a stub transport. I seeded `launcher.json` only in the fixture's temporary home, with `version: 1`, `issue_chat: true`, and the resolved path of the fixture's inert `coordinator-start`. No live Herdr transport or owner window was used. All capture processes exited.
- All seven After crops are pixel-identical to the accepted crops. In both themes, the single case goes from 0 and the empty message to 1 and **Resend**. The mixed case goes from 1 to 2 and retains the ordinary question. Both tooltips keep the coordinator line and point to **Resend**. The uncertain Go extra offers **Open decision**, not **Resend**. In the new light Before crops, main centers the single empty state higher and changes the mixed crop's bottom six pixels. No picked After changed.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::wake -- --skip input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits` passed: 197 tests, zero failures. Original failing-first runs are in [report-r2](report-r2.md#evidence). `docket check --json` in the ticket checkout returned `valid: true`, zero errors, and 8 warnings.

## Review notes

- **Standards.** The conflict resolution preserves main's footer and the existing delivery state machines. No protected files or lint settings changed. `git diff --check` against current main is clean. The diff against the brief's older base finds two Markdown hard breaks, in `builds/docket-gi0/report-r2.md:13` and `builds/docket-p9m.19.15/report.md:29`. The same check against main alone finds both. No open Critical or Important findings in the ticket diff.
- **Spec.** The focused suite verifies the count, priority order, tooltip, and that answer Resend clears the row and `!`. The captures confirm the approved layout at both sizes. The window's warnings name current controls when there is a recovery action. `docket ui state` keeps its diagnostic copy. I did not separately exercise a screen reader or a keyboard-only retry.
- **Risk.** The merge resolution changes presentation only. The focused suite exercises answer replay, capped approval replay, and confirmed and uncertain Go outcomes with a stub. A retry sends another notice, not another owner decision. The uncertain Go test confirms there is no replay. The merge changes no receipt format or wire fields. No ranked-slot-grant delivery record was added, so there is no row for that kind of notice. No live send was attempted.

## Try it

From the build worktree, replay the native fixture:

```sh
python3 .pi/delivery-capture.py .pi/r4/docket-after .pi/delivery-pointer .pi/r4/try-mixed 1198 dark mixed
```

Open `.pi/r4/try-mixed/desk.png`. Expect **All decisions · 2**, with **Resend** above the ordinary question. To inspect the tooltip, use `single` in place of `mixed` and a new output folder, then open its `tooltip.png`. The fixture seeds its own temporary Git checkout. There is no preview service, URL, database, walkthrough JSON, or recording for this native window.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

[Full gate log](gate-fail-1.log) at `11632ec02b35341e9e7d85beef113b62888e236b`. `check_gate` passed. Format and Clippy passed. The window suite finished with 1,107 passed and exactly the two failures the coordinator reproduced on main:

```text
test input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content ... FAILED
test input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits ... FAILED
```

The test command exited 101; closeout exited 1. The gate stopped before dependency and script checks. No passing gate receipt for this HEAD. I left both tests untouched as directed. Remaining: `docket-p9m.25` owns the two main failures; rerun the gate against the next integration tip after that fix lands.

Terminals `t7f3` (focused tests), `t7fj` (builds), `t7fs` (captures), and `t7fx` (gate) have exited. No child agent sessions started.
