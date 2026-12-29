# Keep the coordinator footer on one row

Merged main at `80a001c7fc96bca99fc5d637671fe9bf0a8140eb` in `bd99c69a95ba8a81366bc638f4d26b8cf5dd5a4e`, then implemented **One row, shorten the title** in `d0471c774540bdd68759e9e0a210ed99abb3867c`.

The footer measures its actual controls, text, gaps, and padding before rendering. A row fits when its measured width, rounded up, is no wider than the viewport minus the frame trim. The narrow layout tries the full row first, then icon-only Check-ins and the running count without the waiting text. Only if that row still does not fit does the epic title ellipsize. The repo button, the epic verb and `coordinator` suffix, and the right-hand controls keep their space. Wide rows keep main's existing density choices when those fit. The old stacked fallback remains only if the measured minimum single row cannot fit, as in the 240 px regression fixture.

Visual change: docket-xg4.42/epic-long-658-light: Both named coordinator actions, the stalled chip, Check-ins, `1 running`, and Limit fit on one row. Only the epic title inside its button ellipsizes.
Visual change: docket-xg4.42/epic-long-1198-dark: The wide comparison keeps the full epic title and is pixel-identical to main.

## Evidence

Captured: 80a001c7fc96bca99fc5d637671fe9bf0a8140eb d0471c774540bdd68759e9e0a210ed99abb3867c

[Manifest](evidence/manifest.json). Private headless Sway, fictional Atlas repo, and fixture Herdr data. Both captures checked window size, epic, and source SHA before cropping. The launcher contract was seeded only in the fixture's temporary `XDG_CONFIG_HOME`; `launcher.json` points to the resolved fixture `coordinator-start` stub. Crops contain only the footer. The Sway and Docket PIDs exited, and no scratch Docket window remains.

### Pixel differences

`magick compare -metric AE` returned **0** for both After crops against the approved `ellipsize.png` files pinned at `52c0c7eea321f7193412009e7febb78a2cba8223`. Both Before crops also matched their pictured Before files (AE 0). At 1198 px the new Before and After matched each other (AE 0). The two long-title keys replace the five keys from the superseded Condense pick.

### Tests and gate

- RED: `cargo test -p docket-window --locked long_initiative_title_shortens_at_658` failed on merged main because the repo coordinator button was off the footer row. It passes with the fix. A separate long-warning test caught the stalled chip overlapping Check-ins until the row reserved the two coordinator buttons' measured minimum widths.
- GREEN: strict `cargo clippy -p docket-window --all-targets --all-features --locked` and 38 focused footer tests passed. They cover the switch at adjacent widths and changing available room by removing the stalled chip, Check-ins keyboard activation and tooltip, the rendered AccessKit names, the epic tooltip, the scoped launch target, the 900 px Focus case, and the 240 px stacked fallback.
- The full gate also ran the width sweep: every integer width from 658 through 1198, in dark and light, with and without stalled work, for no coordinator, repo coordinator only, and repo plus epic coordinator. It checks ordering, containment, and a common row for every control.
- `docket check` reported valid with no errors and nine warnings in the ticket checkout.

Full gate ran once on `d0471c774540bdd68759e9e0a210ed99abb3867c` from the main checkout:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Terminal `t7jr` exited 0: `check_gate docket-xg4.42: ok` and `gates feat/docket-xg4.42-footer-condense: ok`. The single recorded command in `gates.json` is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0. Its tracking-base entry is `178db9e8f56b7ed44f3cf5523db252f2f4bf4dd9`; the requested capture baseline is `80a001c7`.

## Review notes

- **Standards:** Reviewed against the brief's base and isolated this round's product diff from the merged upstream changes. Fixed two Clippy findings by extracting the button/layout helpers and using typed accessibility-tree test data. No open findings.
- **Spec:** Fixed the warning-overlap case and retained the measured stacked fallback below the pictured range, as directed. Both new captures match the pick; no open findings in the supported range.
- **Risk:** No persistence, wire, public API, shared config, or concurrency change. The coordinator actions keep the same handlers; the condensed Start test exercises the existing scoped launcher target.
- No browser checks or test sessions. Worktree clean; nothing pushed. Publication remains with the coordinator.

## Try it

Open the [658 px Before](evidence/epic-long-658-light-before.png) and [After](evidence/epic-long-658-light-after.png). In After, both coordinator buttons and all capacity controls fit on one line. The [1198 px After](evidence/epic-long-1198-dark-after.png) still shows the full title. To replay the native capture, run `python3 .pi/r4/capture-options.py r5-after d0471c774540bdd68759e9e0a210ed99abb3867c` from the build worktree. It seeds and closes its private fixture. No preview unit, URL, database, or browser recording applies to this native window.
