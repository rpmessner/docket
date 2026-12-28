# docket-n0r.8 — Custom steps

Design: docket-n0r.8 docket-q-79b0f44f203d7cd1 7805e5dcd81ad532e415addbc079e1e732de059e6f88b356fd24bc96ee3cd7b3 A: build as drawn, but say 'No install command'.

Captured: 30602ff23f8e89db94595f1f3fdb112a87aba8cb ebc35b190a3a928a2f97d9de5d0cb31f90e0c957

## What changed

- **Settings:** Add, edit, remove, or reset custom steps before the pull request and after the merge. Invalid fields keep the typed text. The form only edits the draft; Preview and save still writes the version.
- **Install:** An undeclared Install says **No install command**, without timing controls. **Replace with a step** is separate from **Add another step**. After Save, the existing Install choices control the replacement. The rule copy carries it once as `install_step`, separate from `custom_steps`.
- **Ticket:** The drawer reads recorded results newest first, labels earlier attempts, and shows a duration only if recorded. It reads the separate Install receipt without changing the ticket's status or adding a stage.

## Evidence

65 focused core tests and 33 focused window tests passed on the final head. Focused strict Clippy passed. The failing-first checks covered draft creation, invalid fields, previewing a rename, older and timed receipts, and saving and reading the separate Install replacement. After the merge round, removing the only unsaved step exposed a nested store lock; the regression test now passes with the discard applied inside the existing lock. Logs: `/var/tmp/docket-n0r.8-custom-steps/` (`*-red.log`, `core-final.log`, `window-final.log`, `clippy-final3.log`).

All five 1600px light pairs use made-up data captured in private Sway. PNGs and `manifest.json` are in `~/dev/utils/docket/builds/docket-n0r.8/evidence/`.

| Capture | Difference from the selected picture |
| --- | --- |
| `no-steps-1600` | The settings pane matches pixel for pixel. The adjacent Install summary says the newly picked **No install command**. |
| `add-step-1600` | The editor matches pixel for pixel. Only that adjacent Install summary differs. |
| `invalid-field-1600` | The editor, disabled button and inline error match pixel for pixel. The real saved fixture also shows the existing local-save message in the header. The Install summary uses the new pick. |
| `step-results-1600` | The card matches except for the mock's **Example data** label. The drawer shows **Stalled**, the current timeout, **Finished in 42 s.**, and the earlier failure from receipts. |
| `install-words-1600` | The row matches the selected `A-install-words-1600.png` pixel for pixel when cropped to the same row. The adjacent Custom steps row is not part of the crop. |

An extra headless frame confirmed the separate **Replace with a step** and **Add another step** buttons. OCR missed those two labels in the extra frame; I checked them visually and the window test clicked the replacement. For composition, the inline error stays next to its own field (law of proximity). For affordance, the draft action is visibly disabled while the field shows the reason; Save remains separate.

## Try it

Desktop only: no preview unit, URL, database, browser walkthrough, or recording. Open the candidate with `/var/tmp/docket-n0r.8-custom-steps/target/debug/docket ui` and choose a registered scratch project:

1. Open **Projects → gear → Before the pull request → Add a step**. Name it **Build samples**, enter `printf 'samples built\n'`, and try a `0`-second limit. Expect the limit error and both typed fields to stay. Change the limit to `30`, then **Add to draft → Preview and save → Save**.
2. Start a fresh scratch ticket. At publish, expect **Passed** on the ticket. Edit the step to `exit 4`, save, and start another scratch ticket. Expect **Failed**, exit code 4, and no opened pull request. The separate send-back and owner-notice checks need the updated Skills runner.
3. On a scratch project with no declared Install command, open **After the merge → Custom steps → Replace with a step**. Stage `printf 'installed\n'`. Install must still say **No install command**. Save, then reopen Install to see **Always / Only for risky changes / Never**. The updated runner is needed to try executing this replacement.

## Review notes

- **Standards:** Draft and form actions use their state tables. The settings store owns writes; dispatch owns shell execution. Fixed the merge-round nested lock, and reran focused tests and strict Clippy. No lint exceptions.
- **Spec:** Retained the merged Install choices and no-command state. Docket's stage list and release targets are unchanged. The installed Skills runner passed seven isolated launch and close-out tests for ordinary steps: it uses the build's saved copy, blocks a failing or timed-out pre-PR step, and leaves the merge and ticket intact on post-merge failure. **Still dependent on Skills:** preserving live retry history and timing (`sk-04s.16`), executing a replacement once under the Install policy (`sk-04s.17`), sending back pre-PR failures, and notifying the owner of post-merge failures. Those actions were not verified live. The drawer's retry/history evidence uses the agreed receipt shape in fixtures.
- **Risk:** A stale edit cannot replace an intervening change to the same list. The version and rule-copy test verifies the replacement appears exactly once in the exported copy and is absent from `custom_steps`; it does not prove external scheduling. Optional receipt fields let current Docket read old records. Older Docket binaries that reject unknown settings fields need upgrading before a replacement is saved.

The receipt files are `builds/<ticket>/steps-<point>.json` with `{point, steps, earlier_attempts?}`: `steps` is latest and `earlier_attempts` is an oldest-first array of step arrays. Entries have `name`, `point`, `status`, `time`, and optional `log`; the additive timing keys are `ended`, `seconds`, `timed_out`, and `limit_seconds`. `steps-install.json` uses `point: "install"`. The installed runner still overwrites earlier attempts and does not emit the added timing fields or Install receipt.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.8 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit `0`: `gates feat/docket-n0r.8-custom-steps: ok`. `builds/docket-n0r.8/gates.json` pins the `Captured:` commits and the exact gate command. Timings: fmt 4s; clippy 85s; no-desktop 30s; test 1657s; deny 1s; lint-floor 0s; guard-text 2s; script-tests 31s; mac-tests 0s; total 5120s including 3310s in the gate slot queue. `docket check` passed with existing warnings.

Product commits: `9e267a89`, `03bd94db`, `52d1a292`, `36a3a852`, `ebc35b19`; merge rounds `55060c42`, `353cb368`. The worktree is clean. Cached `origin/main` advanced to `44abba5b` (#649) during the gate; that tip is not included in this report's capture or gate.

Gate terminal `t101r` exited. Scratch terminals `t9cf`, `t9cm`, `t9cp`, `t9cs`, `t9cz`, `t9d0`, `t9d2`, `t9d4`, `t9d5`, `t9d6`, `t9d7`, `t9d8`, `t9db`, `t9dc`, `t9dd`, `t9df`, `t9dh`, `t9dk`, `t100b`, `t100c`, `t100v`, `t1010`, `t1015`, `t1018`, `t1019`, `t101f`, `t101h`, `t101m`, `t101n`, and `t101p` have ended. Private Sway windows are closed, and the temporary base source tree was removed.
