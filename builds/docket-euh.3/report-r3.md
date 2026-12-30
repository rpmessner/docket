# Row-menu recapture for PR #662

Captured: a395423dd399452f81d83648320fc44ebbbfc15a fe8a93683c24f129621dc00aace7e808859c53f9

Merged `origin/main` with #660, contract v4, without conflicts or follow-up code changes. Nothing was pushed.

I built both commits with `cargo build -p docket-cli --locked` in the normal `dev` profile. Both ran in the same private Sway session with the 1600 × 1000 light-theme window, synthetic Harbor data, and offline Herdr and forge stubs. The fixture has no forge remote. I closed both windows and stopped the private Sway session.

## Comparison with the previous capture

ImageMagick measured zero changed pixels in each of the 16 images: `row-keys`, `backlog-kept`, `backlog-new`, `proposal-refusal`, `work-new`, `work-awaiting`, `work-approved`, and `close-confirm`, before and after. The first trial had an unparked synthetic epic and showed different lists. Restoring the prior fixture's parked epic and its saved restore record eliminated those differences. Each final before image differs from its paired after image. I replaced the captures under the existing filenames and left the [manifest](evidence/manifest.json) unchanged.

`close-confirm` still shows the entry point in each image. I opened the old button and the new menu item and saw the same confirmation text and Confirm and Cancel buttons. I canceled both without closing the epic.

## Checks

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0, including 1,270 passing window tests. `docket check` passed in the worktree and main checkout. I did not test against a live Herdr or forge.
