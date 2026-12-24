# Recapture the footer on current main

Merged `origin/main` without conflicts in `a54894d1ea452cf4d93543888930c34e930b8771`, using `chore(docket-xg4.42): merge main into feat/docket-xg4.42-footer-condense`. No product edits or push.

Visual change: docket-xg4.42/epic-long-658-light: Both coordinator buttons and the capacity controls fit on one row; only the epic title inside its button is shortened.
Visual change: docket-xg4.42/epic-long-1198-dark: The wide footer still shows the full epic title and matches main.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c a54894d1ea452cf4d93543888930c34e930b8771

Replaced all four PNGs and rewrote the [manifest](evidence/manifest.json) with the same keys and filenames. Both revisions built with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 … cargo build -p docket-cli --locked`. The same `.pi/r4/capture-options.py` ran both binaries in private headless Sway with a fictional Atlas repo, fixture Herdr data, and `launcher.json` only in the fixture’s temporary config. It checked the SHA, viewport, repo, and epic before cropping. The crops match the accepted sizes: 658×88 Before, 658×46 After, and 1198×46 for both wide pictures. No tab bar is in frame.

### Pixel differences

`magick compare -metric AE`:

| Change key | New After vs accepted After | New After vs approved pick | New Before vs previous Before |
| --- | ---: | ---: | ---: |
| `epic-long-658-light` | 0 | 0 | 0 |
| `epic-long-1198-dark` | 0 | 0 | 0 |

There are no differing pixels to explain. Main changed neither captured footer. The approved reference is `ellipsize.png` from `52c0c7eea321f7193412009e7febb78a2cba8223` for each key; the old five-key Condense pick was superseded.

## Review notes

- **Standards:** Reviewed the merge against the brief’s base and separated the incoming main changes from the reviewed ticket. The full-index binary diffs `80a001c7..d0471c77` and `d1d3a1c..a54894d` match byte-for-byte; nothing under `crates/docket-window` changed in the merge. No new findings.
- **Spec:** Both fresh After crops match the accepted evidence and the owner’s pick. No changes to the tested layout or behavior. The previous width sweep and input tests were not rerun in this recapture-only round.
- **Risk:** No new ticket changes to persistence, wire formats, public APIs, configuration, or concurrency.
- Build/capture terminals `t7kr` and `t7kt` exited 0. Their Sway and Docket PIDs exited, and no scratch Docket window remains. `docket check` in the ticket checkout reported valid, no errors, and 10 warnings. No child test sessions.
- **Remaining:** Publish runs the gate on the new head. No gate was run in this round.

## Try it

Open [658 px Before](evidence/epic-long-658-light-before.png) and [After](evidence/epic-long-658-light-after.png). The epic button should keep `Focus` and `coordinator` while its title shortens. To replay the native fixture, run `python3 .pi/r4/capture-options.py r6-after a54894d1ea452cf4d93543888930c34e930b8771` from the build worktree. It seeds and closes its private fixture. No preview unit, URL, database, or browser recording applies.
