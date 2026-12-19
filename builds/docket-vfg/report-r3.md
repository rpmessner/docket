# Report r3: docket-vfg (partial)

Status: **partial**. The Board fix, captures and final gate are done. Not done: idle-CPU numbers (blocked by an owner-only guard), a pause for hidden or off-screen windows, and the Timeline glyph (coordinator decided: leave as text).

## Summary
- **Board root cause.** The Building glyph used `with_timed_transformation`. gpui moves those sprites only in its frame loop (`advance_scene_animations`, called right before present). A headless test window never runs that loop, and every `draw()` re-renders the glyph at pose 0. So the Board frames could not change in the harness. Graph frames changed only because the Graph's own breath/flow motion redraws the view, not because the glyph turned. Board and Graph have the same glyph code path; this was not a Board-only element bug.
- **Fix.** The Building glyph now uses `with_animation` with `Animation::new(800 ms).repeat_synced().with_max_fps(8)`. The turn is ten 36° steps (`BUILDING_POSES`), picked by comparison so no float arithmetic enters the window crate (clippy `float_arithmetic` is denied). Reduced motion draws the starting pose, so the glyph is still.
- **Tests.** `input_tests/building_glyph.rs`: Board, List, Graph and All projects frames 400 ms apart must differ; Board under reduced motion must stay identical. The Board test failed before the fix and passes after. `building_turn_tests` checks the constants and the pose table.
- **Other places.** List and All projects pass the same frame check. Graph passes, but its own breath motion confounds the check, so it does not prove the glyph alone turns. Timeline has no glyph (text state only); left as is per the coordinator.
- **Herdr period.** Not measured; 800 ms kept. The PR should say Herdr's own period wasn't measured, and why: the scratch Herdr sidebar never listed the working agent, so no indicator frames could be taken.

## Evidence
Captured: 5cf1ebd3 f819187c

- Gate: `closeout.py gate docket-vfg --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate docket-vfg: ok`, `gates feat/docket-vfg-spinning-glyph: ok`. Passing HEAD `f819187c`. Log `/tmp/vfg/gate-r3c.log`.
- Commits: `d054d3a2` (animation fix + tests), `21a79e0c` (ten poses, clippy), `f819187c` (`headless_frame` from docket-platform, platform boundary guard).
- Captures: 24 PNGs in `evidence/` (4 before at `5cf1ebd3`, 20 after at `f819187c`), names per `manifest.json`. Before frames retaken this round at `5cf1ebd3`; the before tree is unchanged.
- Frame comparison (byte difference, after frames):
  - Board 1198 dark, frame 0 vs 400 ms: 213,328 bytes differ. Reduced vs frame 0: 0.
  - Board 658 light, frame 0 vs 400 ms: 193,231 differ. Reduced vs frame 0: 0.
  - Graph 1198 dark and 658 light differ too, but see the breath caveat above.
- ux-critique (final board captures, 1198 dark at 200 ms): the turn reads as a spinning ring, angle differs from frame 0, and layout does not move. Pre-existing and not changed: the gap between the glyph and the ticket id on cards is about 40 px, and the footer "Running: unknown" is an artifact of no Herdr in this harness. Not fixed (out of scope).
- Idle CPU: **not measured**. The method needs a live `docket ui` on a repo the owner registers. In the scratch repo I ran `docket repo add --owner` and the guard refused it: "Owner action or unclear target: ask the owner through a docket question." I did not work around it. The owner's `docket ui` (pid 3908171) is untouched.
- Scratch cleanup: headless sway for the `docket ui` attempt was stopped, `/tmp/vfg-r3` removed. `/tmp/vfg-herdr` left alone as asked. No `hc` terminals of mine are running. The capture harness is untracked and kept at `/tmp/vfg/vfg_shots.rs`; it is not in the worktree.

## Merge Danger
- The Building glyph now re-renders its containing view at up to 8 fps while any Building glyph is on screen (gpui's animation path), instead of moving a painted sprite. That is a CPU cost, unmeasured (see above). It is the main risk of this change.
- The turn moved from a smooth timed rotation to ten steps. The steps are visible at 8 fps; the owner should judge whether it still looks like Herdr's indicator.
- Animation id `building-turn` is shared by every glyph. The phase is synced, so glyphs in the same parent show the same pose; not tested beyond the board/list/graph frames.

## Review notes
Standards: `BUILDING_POSES` uses literal radians (clippy-clean, no float arithmetic). `building_turn` is a plain function. The window test helper is a copy of the capture seed (`building_glyph.rs`); it is deliberately local.
Spec:
- Only the Building glyph changed; Ready, Blocked, Done glyphs, colours and sizes are unchanged. ✔
- Reduced motion keeps the glyph still. ✔ (test)
- Bounds never change while it turns. ✔ (`building_glyph_turns_without_moving_its_box`)
- Turns on Board, List, Graph and All projects. ✔ (test; Graph and All projects confounded by other motion)
- **Open, Important:** "paused when the window is hidden or the glyph is off screen" is not implemented. gpui's animation path has no visibility hook I could use in this pass. Needs its own change.
- **Open, decided by coordinator:** Timeline rows show no Building glyph; left as coloured text.
Risk: no persistence, wire-format, public API or shared-config changes. Concurrency: the animation is per element on the app's synced clock. Unverified: CPU (blocked), the off-screen behaviour, and the feel of the ten-step turn in a live window.

## Remaining work
1. Idle-CPU numbers (10 spinning glyphs vs static view) once the owner registers a checkout for `docket ui`, or the owner runs the measurement.
2. Pause the animation when the window is hidden or the glyph is off screen (Spec, Important). Needs a design decision on how to detect off-screen in gpui.
3. Owner call: is ten steps per turn right, or should it go back to smooth motion (which needs a visible frame loop to test)?
4. Timeline glyph: follow-up ticket if the owner wants it there.
5. Herdr's own period: not measured (closed by coordinator); keep 800 ms and say so in the PR.

## Try it
Not run. The window is native (`docket ui`), so no devserve or walkthrough, per the brief.
