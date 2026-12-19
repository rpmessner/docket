# Report r2: docket-vfg (partial)

Status: **partial**. The merge, captures and gate are done. Herdr's own period was not measured, so BUILDING_TURN stays at 800 ms (fallback b). Idle-CPU, ux-critique, the preview and the walkthrough are not done.

## Summary
- Merged `origin/feat/docket-dnc.37.3-split-desk` (tip `5cf1ebd3`) into the branch. Clean merge, now at `a1d29131`. No new product commits this round.
- Measured Herdr's own indicator (option b, then option c). Not measured: the scratch Herdr sidebar never showed the working agent, so no grim frames of the indicator. Details in `evidence/herdr-sample.md`.
- Retook the captures at 800 ms: before at `5cf1ebd3` (no spin code), after at `a1d29131`.
- Final gate passed.

## Evidence
Captured: 5cf1ebd3 a1d29131

- Gate: `closeout.py gate docket-vfg --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → exit 0, `check_gate docket-vfg: ok`, `gates feat/docket-vfg-spinning-glyph: ok`. Log at `/tmp/vfg/gate-r2.log`. Passing HEAD `a1d29131`.
- Captures: 24 PNGs in `builds/docket-vfg/evidence/` (4 before, 20 after), named per `manifest.json`.
- Pixel check (byte-compare of PNGs, after frames):
  - Graph 1198 dark: frame 0 vs 200 ms differ (175,656 bytes); frame 0 vs 600 ms differ (173,137). Reduced vs frame 0 differs (164,757). Graph 658 light is similar.
  - **Board 1198 dark and board 658 light: all frames identical** (0 bytes differ). The board does show the Building glyph (lane header and cards, `after-board-1198-dark-0.png`), but the headless capture does not show it turning. See Open risk.
- Scratch-Herdr attempt: real pi (haiku, read-only) in the scratch core reported `status {app: pi, state: working}` via `hc get`. Its sidebar never listed the agent, so no indicator frames were taken.
- Cleanup: all scratch processes stopped (scratch herdr-app, its core serve/connect/hold, scratch zsh and pi terminals, headless sway). The owner's 11 herdr processes were not touched. Scratch dirs remain at `/tmp/vfg-herdr` (no processes).

## Merge Danger
- Merge `origin/feat/docket-dnc.37.3-split-desk` brings in the dnc work (slots, work-branch, approval retry, send-back). Those changes are not reviewed here; they are the dnc branch's.
- The capture harness (`vfg_shots.rs`) is untracked scratch. I moved it to `/tmp/vfg/vfg_shots.rs` so the gate could run. It is not in the branch.

## Review notes
Standards: not separately re-run this round. The diff is the earlier `3f1d4a9a`, `0e690220`, `18d53f96` commits (`BUILDING_TURN`, `with_timed_transformation`, `with_max_fps(8.)`, box-stability test). It uses gpui's timed transform, so layout is unchanged. No new code was written this round.
Spec: the owner's look ("spin like the herdr ones") holds in the graph captures. Two gaps: (1) speed is pi's spinner period, not Herdr's (unmeasured); (2) the board frames do not visibly change in the capture (below).
Risk: no persistence, wire-format, public API or shared-config changes in this diff. The 8 fps cap is a per-glyph `with_max_fps`, not a shared clock.
Unverified: idle CPU with 10 spinning glyphs against the static view (not measured); the reduced-motion pose is not confirmed identical to a static frame (differs from frame 0 by a few bytes).

## Open risk: board glyph does not show in the capture
The board Building glyphs use the same `state_mark_sized` path as the graph, which does animate. The board captures are byte-identical across frames. Either the headless screenshot doesn't advance the sprite on the board (test harness), or the board does not repaint the spin. I did not establish which. Until a live window confirms the board spin, do not claim it works on the board.

## Remaining work
1. Measure Herdr's own working period (scratch Herdr sidebar never showed the agent). Until then 800 ms stays.
2. Confirm the board glyph spins in a live window (the headless capture can't show it).
3. Idle-CPU measurement: 10 spinning glyphs vs the same view static (`animation-performance`).
4. `ux-critique` on before/after captures.
5. Preview and walkthrough: none run yet. For user-facing work, `devserve` and `walkthrough record` are required; not done this round.
6. Fresh code-review pass (Standards, Spec, Risk) on the current diff.

## Try it
Not run this round (no preview started). Previous round's preview is not applicable; the branch has no new product changes beyond `18d53f96`.
