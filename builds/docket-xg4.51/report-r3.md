## Summary
- The footer's epic coordinator button reads "Focus epic coordinator" / "Start epic coordinator" wherever the epic title does not fit the row. The tooltip holds the full title, and the accessible name stays the whole title. Where even that does not fit, the footer stacks and shows the full title. There is never an ellipsis or a doubled space.
- This round changes no code. It merges `origin/main` (which contains "Merge pull request #580"), recaptures the pictures from the real `docket ui`, and corrects one report line.

Captured: 817b4155200cfae0b94d04d05acab84165a58a85 147722a87f76610f9d8f49cf2315ed530c0b6384

## Evidence
- **Pictures:** the real `docket ui` in a private headless Sway, with its own XDG dirs and made-up Atlas data. A fake `hc` supplies live terminals, and `launcher.json` exists only in the fixture home. Before = a separate build of the merged `origin/main` commit `817b4155` (a `git archive` copy with its own target dir). After = this head `147722a8`. Same fixture, and tight crops of the footer only. Files are in `~/dev/utils/docket/builds/docket-xg4.51/evidence/`, named `<change>-before.png` and `<change>-after.png`, with `manifest.json` as a list of rows.
  - `focus-600-dark`: stacked, the full title on its own row. Before and after are identical (no regression).
  - `focus-620-dark`: before "Focus S… coordinator". After, the row cannot fit the word, so the footer stacks and shows the full title.
  - `focus-658-light`: before "Focus Search… coordinator" (with a gap around the ellipsis). After "Focus epic coordinator" inline.
  - `start-620-dark`: before "Start R… coordinator". After "Start epic coordinator" **inline**.
  - `start-658-light`: before "Start Review n… coordinator". After "Start epic coordinator" inline.
- **Correction:** the previous report said `start-620-dark` is stacked. That came from the offscreen test fixture, whose row is wider. In the real `docket ui` capture, Start at 620 px is inline "Start epic coordinator", as in the mockup. The Focus case at 620 px is stacked.
- **Mockup comparison:** I could not load the pinned mockup pictures, so I compared against the written mockup report. 600 (stacked, unchanged), 620 Focus (stacked), 620 Start (inline word), and 658 Focus and Start (inline word) all match it.
- **ux-critique on the pictures:** the word button sits flush against "coordinator" with no gap. The repo and epic buttons stay on one baseline. The stacked footer keeps the repo button, then the epic button with the stalled chip, then the capacity row. Nothing overlaps or clips.
- **Tests:** unchanged from the last round. The render test covers Focus and Start at 600, 620, 640, 658, 660 and 1198 px. The tooltip unit test and the existing footer tests pass.
- **Final gate:** `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `gates fix/docket-xg4.51-epic-word: ok`. Recorded at HEAD `147722a8`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

## Merge Danger
- UI-only label rule in `crates/docket-window/src/connection/initiative.rs`, plus tests. No persistence, wire format or public API.
- The merge of `origin/main` (`817b4155`) was clean.

## Review notes
- Standards, Spec and Risk: unchanged from the last round, with no new code. The merge did not touch the footer files.
- The captures are throwaway. The script lives in my scratch folder and is not committed. All private Sway and Docket processes exited (`pgrep sway` is empty), and no window was left open.
- Not verified: the pinned mockup pictures themselves (the URLs did not load), so the match to the mockup rests on the written report.
