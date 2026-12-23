## What changed

Send back reloads a changed record for the same pull request and head. If the record is undelivered, the window checks that the card still allows Send back and makes one more attempt. If the record shows delivery, the card displays the receipt below the requirement chips and before Pictures. Send back disappears, and “Already sent back” and “Needs new commit” sit beside disabled Approve on Local.

The receipt shows “Sent back,” the timestamp, and the recorded blockers. It shows no sender or typed reason because docket does not record them. The card keeps its one-click flow. The CLI, record format, and `Attempt::publish` refusal rules did not change.

The Mac incident was the already-delivered case. The ticket records that docket automatically sent the card back eight minutes earlier because its Before picture was 9,509 px tall, over the 8,192 px limit. The card had not picked up the receipt.

## Evidence

- The window input tests `stale_card_sends_after_loading_an_undelivered_request` and `delivered_request_replaces_the_stale_send_back_action` failed before their fixes (`t6jj`, `t6jv`). The first sent no notice; the second showed no receipt. Both passed afterward. The delivered case repeats the click and checks that no notice was sent and the saved record stayed unchanged.
- `cargo test --locked -p docket-window --lib -- send_back delivered_receipt` passed all 19 selected tests (`t6kd`). The tests cover a new head, a repaired picture on the same head, the receipt position at both widths, and the unchanged stale-record refusal from `Attempt::publish`. The workspace gate also runs the stale-version check for `docket remote act`.
- `evidence/manifest.json` lists four before/after pairs from private headless Sway. The made-up cards reuse the design round's oversized-picture and conflict fixtures. The ordinary card was pixel-identical at both widths. The fixture binaries rendered the production card; no capture hooks are in the commit. All capture processes exited.

Captured: 3357f7ebe29c6ac73166ee125180968cb61484cd 3abe5baaa4efde345c153c54f45e7a589e26ca61

## Review notes

- **Standards:** The existing pull decision machine still decides whether Send back can run. The new path only reloads the record and asks the machine again. Fixed the Clippy function-length finding by keeping the delivered layout in its own renderer. No open findings. The merge from `origin/main` brought in unrelated slot-reporting changes, which were not part of this review.
- **Spec:** Checked the selected Requirements row, the unchanged header, and the missing attribution and reason as agreed. Updated a test that formerly expected repairing a picture to re-enable approval without a new commit. No open findings.
- **Risk:** The head lock still guards both attempts, and each uses the record it actually read. The delivered case proves the window does not rewrite the record or deliver again. Fixed the refresh path so an older listing cannot replace a known delivery, and kept the existing warning if saving a delivery receipt fails. No open findings. No live Mac deployment or delivery was attempted.

## Try it

Open the four pairs under `builds/docket-p9m.23/evidence/`. On the changed cards, look below the requirement chips for the timestamp and blockers, then beside disabled Approve on Local for the two-line explanation. To rerun the private native fixture from the build worktree, run `python3 .pi/sendback-capture.py requirements`. It creates its own temporary fixture repository and XDG directories, captures the two window sizes, and closes both windows. No preview service, database, browser recording, or walkthrough applies.

## Final gate

Feature commit `262e151513ddd1a920ac1fbbde852d749d050e8e`. Passing HEAD after the local `origin/main` merge: `3abe5baaa4efde345c153c54f45e7a589e26ca61`. Worktree clean. No remaining work in this build. Sender attribution and a typed reason belong to the coordinator's follow-up.

From `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.23 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t6kk` exited 0 and printed `check_gate docket-p9m.23: ok` and `gates fix/docket-p9m.23-sendback: ok`. `gates.json` records the single listed command, exit 0, and the passing HEAD. `docket check` reported 0 errors and 44 ticket warnings in the main checkout.
