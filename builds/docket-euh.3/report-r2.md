# Row-menu recapture for PR #662

Captured: 49442d11c5a8e3e034f230a751bbb38f9b713a2c 4868b99c94aa503d93c3b9b334279d7e47459b6a

`origin/main` merged without conflicts or follow-up fixes. The fetched base still matched the remote tip at handoff. Nothing was pushed.

I rebuilt both commits with `cargo build -p docket-cli --locked` in the normal `dev` profile. Both runs used the same private Sway session, 1600 × 1000 light-theme window, synthetic Harbor project, and offline Herdr and forge stubs. The fixture has no forge remote. I closed the scratch windows after capture.

## Comparison with the previous capture

ImageMagick measured zero changed pixels on both sides of every [pair](evidence/manifest.json): `row-keys`, `backlog-kept`, `backlog-new`, `proposal-refusal`, `work-new`, `work-awaiting`, `work-approved`, and `close-confirm`. Each new before image still differs from its new after image. The new captures replace the old files under the same names. The manifest and images outside it are unchanged.

The `close-confirm` pair still shows the entry point: the old Close epic button and the new menu item. I opened each and saw the same confirmation text and Confirm and Cancel buttons. I canceled both without closing the epic.

## Checks

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0, with all 1,270 window tests passing. `docket check` passed. I did not test against a live Herdr or forge.
