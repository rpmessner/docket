# docket-lqi.29 — Filled

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 d57a49427a7797b81a3d1eab379884dea71ca04a

## Summary

Each check now has one rounded background through View run. Zero counts use the same neutral fill on Board cards. Answered shows its exact nonzero count in the standard pill. Both Show decisions and Hide decisions place the tooltip below the button. No action or copy changes.

Commits on `fix/docket-lqi.29-retina-details`: `0489a1af` fills, `3e4516bf` pill and tooltip, `31fc4e1e` test channel names, `d4a1f98e` merge of `3c004120`, `d57a4942` merge of `20811954`. Clean worktree. No child terminals or scratch windows.

## Evidence

`~/dev/utils/docket/builds/docket-lqi.29/evidence/manifest.json` lists four before/after pairs, checks-658 and desk-1198 in dark and light. All eight whole-window 2× PNGs matched the published Today and Filled pictures at `e0a00780` with zero differing pixels (ImageMagick AE). Recaptured both sides at 1× and 2× on the requested refs. All 16 PNGs matched the prior comparison byte for byte. Additional 1× captures are in `.pi/20811954/one-before/` and `.pi/20811954/one-after/` in docket-retina2.

Used Request::Shot with a fictional photo project, two failed checks, No epic tickets and a fixture total of 82. Shot creates a pointerless window, so the temporary fixture replayed the old tip at the icon center and exposed the new anchored tip. Removed the fixture before the gate. A separate rendered test moves the actual test pointer over both toggle states; it failed on overlap before the fix. The other three regression tests failed on the original link background, missing light tile and missing pill, then passed.

## Review notes

- Standards: fixed Clippy's single-character binding warning in the pixel test. No outstanding findings. Reuses the existing hover/focus handling and theme roles. No new state transitions or lint exceptions.
- Spec: all four requested changes match Filled. The history count remains uncapped, pending badge logic unchanged. No open findings. Native Mac Retina verification remains with the owner; captures here are offscreen GPUI.
- Risk: low. Changes stay in docket-window; no persistence, wire, public API, shared configuration or concurrency changes. Other tooltips keep their pointer or offset positioning. Existing keyboard toggle and pull action tests passed.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Rust summaries: 1097 passed, 0 failed, including 662 window tests. CLI fixtures printed missing evidence/recommendation warnings. Final checks:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1107 tests, 0 expectations)
Ran 10 tests ... OK
Ran 29 tests ... OK
```

Full output: `~/dev/utils/docket-retina2/.pi/gate-final.log`. `docket check` in the main checkout returned valid with no errors and two unrelated claimed-but-idle warnings. `git diff --check` clean.

## Try it

Open the four after PNGs beside their before images in the evidence folder. On the Mac, switch between light and dark with Board and Pull requests side by side. Check that View run stays inside each failed check, Answered has a pill, and No epic zeros have tiles. Hover the pane toggle, click it, and hover again: both tips should clear the icon. Please capture a native Retina screenshot for the final comparison.

Native window only. No browser preview unit, owner, URL, database seed, walkthrough JSON, recording command or video applies.
