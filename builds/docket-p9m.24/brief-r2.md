# Brief: docket-p9m.24

## This build
- Ticket: docket-p9m.24
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.24-send-back-reason on feat/docket-p9m.24-send-back-reason
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.24-send-back-reason
- Base: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c
- Report: ~/dev/utils/docket/builds/docket-p9m.24/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-p9m.24, "Always-visible field". A one-line optional reason sits beside a pull request card's Send back, and Send back still sends with one click whether or not anything was typed. A sent-back card's receipt says who sent it back and why: the owner and the typed reason, the owner alone with no reason, the automatic check with the rule it hit, or today's "Sent back" and time for an old record. Ticket: docket-p9m.24 (`docket show docket-p9m.24`, including its notes).


## Read first
- `builds/docket-p9m.24/report.md` in the main checkout: the design round, its record format proposal and its UX critique. The prototype is on branch `archive/design/docket-p9m.24-*`; use it as a guide only and don't merge it.
- The picked design: `docket question show docket-q-b81210a4b14e7ca1 --json`. A copy is at `builds/docket-p9m.24/picked-question.json` if your rules forbid `docket question`.
- `crates/docket-core/src/pull/sent_back.rs` (`Record` uses `deny_unknown_fields`), the window's Send back (`crates/docket-window/src/pulls/send_back.rs`, `pulls/view/actions.rs`) and docket-p9m.23's receipt on the Requirements row (merged in #547).
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-p9m.24

## Skills
- `tdd` at the core seam (`sent_back.rs`) and the window input-test seam. Write each test red first:
  - Owner send-back with a typed reason: the receipt reads "Sent back by <owner>: <reason>".
  - Owner send-back with an empty field sends, and the receipt names the owner with no reason.
  - Automatic send-back: the receipt names the rule it hit.
  - Old record with no companion: the receipt shows "Sent back" and the time, as today.
  - An old docket binary's `Record` reader still parses the `<head>.json` the new code writes, byte-compatible: the new fields live only in the companion.
  - Keyboard: Send back is last in tab order after the field; Enter in the field doesn't send.
- `ui-patterns` for the field's label, placeholder and receipt wording; `verify-before-claiming`.


## Decisions already made
- Layout exactly as pictured for "Always-visible field": a labelled one-line field beside Send back, 8 px gap. One button does one thing; no tab bars; no confirm step.
- Record format: keep `<head>.json` unchanged. Write optional `sender`, `reason` and `automatic` (rule) to a versioned companion `<head>.receipt-v1` beside it. A missing companion means an old record.
- Paired machines: the recording peer reads the companion and sends an optional metadata field beside `sent_back` in `PullDetails`, leaving the strict nested record unchanged; a peer without it shows the old receipt.
- The receipts (with reason, without reason, automatic, legacy) were pictured under the other option only; build them as pictured there.


## Scope and boundaries
In: `sent_back.rs` and its companion file, the `PullDetails` metadata field, the window's Send back field and receipt, and their tests.
Out: send-back refusal rules and delivery; Approve and its merge guard.
Running siblings: none in `pulls/`. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail on SSH from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-p9m.24 docket-q-b81210a4b14e7ca1 7025ae13d4ba1f3e667618d276d41c979c5906b5cbcf558033b5c095e9eac9f1 Always-visible field


## Done when
- The tests above fail before and pass after.
- Recapture every change the pick pictured, using the same change names, with before = main and after = your head, at 1198 dark and 658 light. Add the four receipts as extra states. Crop tightly to the card. Use a private headless Sway, made-up data, and launcher.json seeded only in the fixture home. Write `builds/docket-p9m.24/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.24 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, the format decision and `## Review notes`. Send `[docket-p9m.24 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.24 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.24-send-back-reason. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
