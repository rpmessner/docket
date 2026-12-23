## Summary

The Local footer keeps the repo coordinator and chat button first. When the selected ticket or highlighted epic belongs to an initiative, a separate button names that initiative's coordinator. Standalone tickets have no second button. Progress replaces only the action that was pressed.

Tickets: docket-mrx
Design: docket-mrx docket-q-5c879ce69e6dc946 a3f5e2c0f359965e44f639a7c5ae8113fc1a73728e417d08b68737d2ee8aa142 Direct

## Try it

After installing this build, open Local and select a ticket in an initiative. Check that the left button names the repo coordinator and chat, and that the next button names the initiative. Click the left button if you want the paired Herdr tabs. Select a standalone ticket and check that only the left button remains.

This is a native app; there is no preview unit, URL, database, browser walkthrough, or video. The private fixture can be replayed from the worktree with `python3 .pi/mrx-evidence.py after .pi/head-target/debug/docket`. It seeds a disposable Atlas repo and uses fake Herdr data and a fake launcher.

## Evidence

Captured: 789724f366defaddba99ff5bf38ef57c21681bc4 1d0c7334d974976566e4e02938a209aa69bf8a1e

- `builds/docket-mrx/evidence/manifest.json` has all five before-and-after pairs and three extra crops. Each uses made-up data in private headless Sway. The baseline initiative-absent crop shows the stalled chip covering Start. The final crop shows both named actions and the full chip.
- All five Direct cases and the long-title test failed on the archived launch base under `cargo test -p docket-window --locked --lib input_tests::footer_scope`. They passed in the build's focused tests and in the final workspace gate. The narrow input tests clicked each Start button and recorded distinct `--pair` and `--scope` commands.
- Actual pointer clicks in the final native window recorded `--pair --focus --expect t4 <Atlas>` for the repo and `<Atlas> --scope atlas-01 --focus --expect t3` for the initiative. With a 440 ms delay in the fake Herdr read, the repo launcher ran about 0.85 s after click-driver start. The footer already showed `Focusing repo coordinator + chat…`, with the initiative button still available. The route recheck precedes the launcher; the build makes the wait visible rather than removing the check. The owner's original intermittent delay was not measured against live Herdr.

## Differs from the picked pictures

- `initiative-absent-658-light` fits on one row. The pictured mockup forced Wrap, whereas the native footer condenses before wrapping. The long-title extra shows Wrap with both button labels intact.
- `repo-only-658-light` retains the short `Limit reached` explanation because there is room. The mockup showed only the running count.

## Review notes

- Standards: split the status, sizing, and click binding code to keep warning-denied Clippy clean. The existing repo and initiative state machine transitions are unchanged.
- Spec: the first full gate found a delivery-warning test that required the warning to stay left of Limit. A targeted vertical-only check confirmed that the warning is above Limit at 658 px. The final test requires strict separation on either axis and keeps both rectangles inside the footer. It still checks that only the affected checkout shows the warning. No layout change was needed for that finding.
- Risk: the two buttons retain their existing route checks and launch paths. The tests and native clicks prove that pressing one does not invoke the other. No launcher protocol, stored data, or global or remote controls changed. Live desktop focus and screen-reader output were not tested. No scratch window or agent test session remains open.

## Final gate

Commits: `2ca3a7df` (footer and tests), `8493623c` (warning bounds test), `1d0c7334` (local merge of the tested base). The worktree is clean. Nothing was pushed.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-mrx --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Terminal `t6wz` exited 0:

```text
check_gate docket-mrx: ok
gates feat/docket-mrx-coord-controls: ok
```

`builds/docket-mrx/gates.json` records that one command at passing HEAD `1d0c7334d974976566e4e02938a209aa69bf8a1e`. It pins the tested base `789724f366defaddba99ff5bf38ef57c21681bc4`. The cached `origin/main` has since advanced to `58aa75d77bb3a2227f2b6c9503b8d426cc1a286f` without window changes. The gate and pictures do not claim that newer base. No product work remains on the tested revision; publication and any further base update belong to the coordinator.
