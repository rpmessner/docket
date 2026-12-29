## What changed

The Requirements row now says “Before picture is 9,509 px tall. Limit: 8,192 px.” The window uses the same number formatter as Pictures. A receipt names the change only when the card has several. “Conflicts with main” is unchanged.

The record format, CLI, and stale-card refresh from [round 2](report-r2.md) did not change. Docket does not record a sender or typed reason, so the receipt shows neither. The Mac incident was the already-delivered case: docket had sent back the 9,509 px picture eight minutes before the click.

## Evidence

- `send_back_receipt_formats_saved_picture_dimensions` failed at the receipt text assertion before the fix (`t6pv`). It passes with a saved receipt and still shows the recorded dimensions after the picture is replaced. `receipt_formats_only_recorded_size_diagnostics` checks height, width, area, and refusal to reinterpret nonmatching text.
- `cargo test --locked -p docket-window --lib -- send_back delivered_receipt pulls::images::tests` passed all 29 selected tests. Warning-denied window Clippy passed (`t6px`).
- `evidence/manifest.json` points to four new card crops from private headless Sway (`t6py`). Both automatic receipts match the picked wording. The conflict crops match round 2 pixel for pixel, and the ordinary control is pixel-identical before and after at both widths. All capture processes exited.

Captured: f8e364126ac4675e58befc9342632ba623d49a88 55f2ff1b8054adfbb49ff3b6f800717a7588ea9b

## Review notes

- **Standards:** The receipt and Pictures share the number formatter and dimension limits. Fixed two Clippy findings in the round's first pass without adding suppressions. No open findings.
- **Spec:** Checked the picked wording and placement at both widths. The input test pins the change name on a multi-change card, and the single-change captures show no prefix. The timestamp, disabled approval, and conflict copy are unchanged. No open findings.
- **Risk:** The formatter matches a declared picture and the entire saved size diagnostic before reformatting it. It leaves unidentified historical blockers unchanged and never substitutes current dimensions for recorded ones. No persistence or approval changes in this round. No live Mac deployment or delivery was attempted.

## Try it

Open the `*-r3-after.png` captures in `builds/docket-p9m.23/evidence/`. Check that the automatic receipt and Pictures panel both use 9,509 and 8,192. From the worktree, `python3 .pi/sendback-capture.py requirements` repeats the private native capture and closes the windows. No preview unit, database, browser recording, or walkthrough applies.

## Final gate

Fix commit `918b42924fbaded13bd7cd44a6faf629830e7e26`. Passing HEAD after merging cached `origin/main`: `55f2ff1b8054adfbb49ff3b6f800717a7588ea9b`. The worktree is clean. No remaining work in this round.

From `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.23 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t6pz` exited 0: `check_gate docket-p9m.23: ok` and `gates fix/docket-p9m.23-sendback: ok`. `gates.json` records the listed command, exit 0, and the passing HEAD. `docket check` reported no errors and 46 ticket warnings.
