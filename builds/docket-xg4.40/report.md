## Summary

Tickets: docket-xg4.40
Design: docket-xg4.40 docket-q-6ea17846fd9293da eba3a0500a3dbc3397db4d1e96b4c0e9a8f9763191b7191efbddc98bfa07e534 Dot over Local
Visual change: With remote machines listed, the whole 8 px revision-mismatch dot sits above Local’s top-right corner. Clicking it opens the same revision card. With no remote machines, nothing changes.

`crates/docket-window/src/machines/view.rs` now anchors the marker and card to a wrapper around Local. The remote strip remains its sibling in the Machines tab list. The solo branch keeps its original wrapper. `crates/docket-window/src/input_tests/machines/revision.rs` checks the marker’s size and position relative to Local at both widths.

Commit: `066773b995805b677ada13ed8ce60182999c4bc1`. The integration-tip merge said `Already up to date`; the baseline is `87e8c8a9b6f5daa20a41e661927cf232ca594e51`. Worktree is clean. Nothing pushed or opened.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 bd9e0df3432707ac8bee0fcccbf748e9884bf9f2

- Native private headless Sway, 1198×800 dark and 658×800 light, with synthetic `studio` and `travel-mac` routes and a mismatched install receipt. `evidence/manifest.json` has the four approved change keys. In each tabs crop, only the old clipped dot and new whole dot differ. The new dark crop matches the approved crop pixel for pixel. The new light crop matches except for the fixture’s `3+` count-pill tint, which is unchanged between before and after. The full-window Board captures also differ in the frame of the animated Building glyph.
- Real pointer clicks at `(116, 14)` in dark and `(105, 17)` in light opened the revision card. See `evidence/native-after-dark-card.png` and `evidence/native-after-light-card.png`.
- `evidence/native-{before,after}-{dark,light}-solo-context.png`: zero changed pixels in both full-window Graph comparisons. Graph avoids the Board’s animated status glyph.
- RED: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window revision_dot_overlaps_the_local_tab_corner_with_remote_tabs`. The 658 px case failed with the dot at x=264 and Local ending at x=119.
- GREEN: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window input_tests::machines`: 44 passed, 0 failed.
- `docket check` in the ticket checkout: valid, no errors; existing branch and ticket warnings remain.

## Review notes

- **Standards:** Ready. No findings. The layout change keeps the solo and grouped wrappers distinct. The test uses the existing machine strip fixture and painted bounds. No new state or lint exceptions.
- **Spec:** Ready. No findings. The two-remote layout, dot click, and unchanged solo layout are covered above. The relaunch action itself was not exercised; it did not change.
- **Risk:** Not required. The diff changes the render tree only, with no persistence, wire format, public API, shared configuration or concurrency changes.
- No remaining implementation work. No child test agents; all scratch program terminals exited. The final capture PIDs and private Wayland sockets were gone after capture.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.40 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t5dj` exited 0: `check_gate docket-xg4.40: ok` and `gates fix/docket-xg4.40-revision-dot: ok`. `gates.json` records the one command and exit 0 at `066773b995805b677ada13ed8ce60182999c4bc1`.

## Try it

Native only: no browser preview, unit, URL, database, walkthrough JSON or video. Once running this build, start with a revision mismatch and at least one remote tab. Click the dot in Local’s top-right corner; the revision card should open without switching tabs.

To replay the isolated check on this machine, run `CAPTURE_PREFIX=replay-native- python3 /tmp/docket-revdot.ncA4nf59/capture.py /tmp/docket-revdot.ncA4nf59/docket-merge-after after`. It seeds its own scratch repo and receipt, captures the two sizes and themes using `grim`, and closes its own windows. No owner window or config is used.

## Merge round

Merged cached `origin/main` (`ebdd0daba673438d93aeee15b92ad090c3724963`) into `bd9e0df3432707ac8bee0fcccbf748e9884bf9f2` without conflicts. The fetch was refused by GitHub with `Permission denied (publickey)`; the coordinator confirmed the cached ref was the requested commit. The diff against that base still touches only the two revision-dot files. Nothing pushed.

Retook all Before and After captures with the same fixture. `evidence/manifest.json` now points at the `merge-native-*.png` captures. Each new Before/After tabs comparison has 82 changed pixels, all at the old or new dot. Both new full-window solo Before/After pairs have zero changed pixels. The new revision-card captures show the card opened by clicking the dot and name the new running SHA.

Old After vs. merge-round After, by picture. The `magick compare -metric AE` column is the value printed by ImageMagick (fractional on these captures). The next column counts exact differing 8-bit RGB pixel triples.

| After picture | Magick AE | Changed pixels | Location |
| --- | ---: | ---: | --- |
| Dark tabs | 0 | 0 | None |
| Light tabs | 0 | 0 | None |
| Dark context | 2109.73 | 13,298 | Footer 13,239; animated Building glyph 59 |
| Light context | 1082.71 | 6,681 | Footer 6,622; animated Building glyph 59 |
| Dark solo context | 2103.71 | 13,239 | Footer only |
| Light solo context | 1078.08 | 6,622 | Footer only |
| Dark revision card | 2411.69 | 14,469 | Footer 13,239; revision SHA line 1,230 |
| Light revision card | 1377.54 | 7,909 | Footer 6,622; revision SHA line 1,230; Building glyph 57 |

Footer differences were at y=756–787. Animated-glyph pixels were within x=224–235, at y=135–146 (dark) or y=222–233 (light). The revision-card text differed within x=83–220, at y=70–80 (dark) or y=73–83 (light), where `066773b` changed to `bd9e0df`. The coordinator accepted both expected non-footer differences. All private capture processes exited and their Wayland sockets are gone. `docket check` returned valid with no errors.

Merge-round gate:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.40 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t5rg` exited 0 on the first run: `check_gate docket-xg4.40: ok` and `gates fix/docket-xg4.40-revision-dot: ok`. `gates.json` records that command passing at `bd9e0df3432707ac8bee0fcccbf748e9884bf9f2` against base `ebdd0daba673438d93aeee15b92ad090c3724963`. Worktree is clean.
