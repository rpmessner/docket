## Summary

Send back still takes one click. A labelled, optional reason now sits 8 px from the button. The delivered receipt names the owner and shows their reason, if any. An automatic receipt names the saved rule; an old receipt still reads “Sent back” with its timestamp and blocker.

Tickets: docket-p9m.24
Design: docket-p9m.24 docket-q-b81210a4b14e7ca1 7025ae13d4ba1f3e667618d276d41c979c5906b5cbcf558033b5c095e9eac9f1 Always-visible field
Visual change: docket-p9m.24/reason-entry-1198-dark: An optional one-line reason sits beside Send back on the wide dark card.
Visual change: docket-p9m.24/reason-entry-658-light: The same field and one-click action fit the narrow light card.

The strict `<head>.json` keeps its original format. `<head>.receipt-v1` holds the sender, optional reason or automatic rule; the reader matches PR, head and timestamp. The recording peer sends an optional `sent_back_receipt` beside the unchanged `sent_back` record. Retries keep the original metadata when present. No production path writes automatic receipts yet, per the coordinator’s clarification; no auto-send behavior, refusal rules, delivery routing or approval guards were added or changed.

## Try it

Open the two pairs in [`evidence/manifest.json`](evidence/manifest.json). Look for **Reason (optional)** beside **Send back**, then compare the four receipt states at each width. To replay the native check from the build worktree with the capture binaries and helper already built:

```sh
python3 .pi/capture-sendback.py target/debug/docket after "$HOME/dev/utils/docket/builds/docket-p9m.24/evidence" --smoke
```

It seeds made-up data and `launcher.json` in a temporary fixture home, runs private headless Sway, and confirms that Enter in the field does not send and that clicking Send back saves the entire reason. Native app: no preview service, URL, database, browser walkthrough or video.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c 860a6457082e5de0ec9271d52579a4102ae902e2

- `evidence/manifest.json`: 20 tight native card crops, including before/after for the picked field and four receipt states at **1198 dark** and **658 light**. Baseline capture `t7pj`; final production capture `t7px`. Both legacy pairs had zero differing pixels. All fixture PIDs exited; no scratch Docket window remains on the desktop.
- `owner_reason_survives_publication` was red with no receipt (`t7n4`) and green with a trimmed reason. `reason_keyboard_sends_only_from_the_button` was red with no field (`t7n9`) and green with a full Enter press/release in the field, then Tab and Enter to send. With metadata rendering disabled as a negative control (`t7pb`), `blank_reason_still_sends_in_one_click` failed on the missing owner and `restored_automatic_receipt_names_the_saved_rule` failed on the missing automatic heading. Both then passed. `restored_legacy_receipt_keeps_the_saved_time` stayed green, as intended for existing behavior. Focused green run `t7p4`: 4 core and 83 window tests; final workspace gate passed at the committed head.
- `canonical_bytes_still_match_the_strict_old_reader` pins the exact canonical JSON bytes; `paired_details_add_metadata_beside_the_unchanged_record` checks readers in both directions; `stale_companion_cannot_supply_metadata_to_a_different_attempt` checks absence, stale timestamp and corrupt JSON. In `t7px`, the actual base executable’s `pull sent-back --json` also returned exactly the same record as the new executable after a real native click with a typed reason.
- `docket check`: 0 errors. `git diff --check`, formatting and warning-denied clippy passed. `t7ph` exited 0 with `check_gate docket-p9m.24: ok` and `gates feat/docket-p9m.24-send-back-reason: ok`. The gate receipt `gates.json` pins `860a6457082e5de0ec9271d52579a4102ae902e2`, exit 0. Exact gate invocation and single recorded command:

```sh
cd "$HOME/dev/utils/docket" && timeout 3600 python3 "$HOME/.agents/skills/dispatch/scripts/closeout.py" gate docket-p9m.24 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

## Merge Danger

**Door:** Two-way. Old binaries still read the canonical record. On rollback, a reason remains on disk but is not displayed.

**Blast Radius:** Send-back. Metadata is not approval evidence and is never added to coordinator notices.

## Review notes

- **Standards — ready.** The existing send-back decision machine still governs the action; the field uses the existing editor and native focus handling. Fixed per-card element identity, accessibility labelling and lint findings. Kept existing action geometry assertions for untouched states; adjusted the short-list test to scroll to the second card’s lower action. No open Critical or Important findings.
- **Spec — ready.** Verified one click with a blank or typed reason, Tab order and Enter behavior, both layouts, and all four receipts. Automatic receipt data is fixture-only as directed. No child agents, push, PR or merge.
- **Risk — ready.** The head lock covers companion-first publication, so an interrupted write cannot attach a reason to a different attempt. Verified canonical disk compatibility against the base executable and peer payload compatibility in core tests. No live mixed-version paired hosts were contacted; no production automatic writer exists to exercise.
