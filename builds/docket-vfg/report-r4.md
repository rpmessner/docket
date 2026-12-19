# Report r4: docket-vfg (partial)

Status: **partial**. The revert, real-window verification, captures, CPU numbers and final gate are done. Not done: an off-screen pause measurement, a Timeline glyph (decided out of scope by the coordinator), and the Herdr period (closed; 800 ms kept).

## Summary
- **Reverted the round-3 animation work** as git revert commits: `5db2c229` (reverts `f819187c`), `be73e94f` (reverts `21a79e0c`), `3ef4a380` (reverts `d054d3a2`). The glyph code is back to `18d53f96`: `with_timed_transformation` plus `with_max_fps(8)`. `building_glyph.rs` is gone. The box-stability and reduced-motion tests (`approved_work::building_glyph_turns_without_moving_its_box`) are kept.
- **Verified in a real frame loop.** `docket ui` ran in my own headless sway (own XDG dirs) on a scratch repo with made-up data (ten Building tickets under one epic, one Ready ticket). Views were opened with a scratch wlr-virtual-pointer tool (`/tmp/vfg-r4/vptr`). The window runs gpui's frame loop, so the timed transforms advance.
- **Result:** Building glyphs turn in Board lanes, List rows, Graph nodes and the All projects Board lanes, and the Active epics overview header glyph turns too. With reduced motion, Board, List and All projects frames are byte-identical to the static before frames.
- **Hidden window:** the window stops using CPU almost completely (0.37% of one core), so gpui stops presenting.

## Evidence
Captured: 5cf1ebd3 3ef4a380

- Gate: `closeout.py gate docket-vfg --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate docket-vfg: ok`, `gates feat/docket-vfg-spinning-glyph: ok`. Passing HEAD `3ef4a380`. Log `/tmp/vfg/gate-r4.log`.
- Binaries: `before` built at `5cf1ebd3` (no spin code), `after` built at `3ef4a380`. Both run as `docket ui` in the same headless sway, same scratch repo.
- Captures: 36 PNGs in `evidence/` (before 16, after 16, after-reduced 4), named per `manifest.json`. Timing logs `times-*.txt` (frames land about 200 ms apart; actual offsets in the logs). The manifest is now an object with `captured`, `method` and `changes`. Old 1198/658 captures are in `evidence/superseded-r3/`.
- Frame deltas (changed bytes, frame 0 vs 400 ms):

| View | after | before | after-reduced vs before |
|---|---|---|---|
| Board lanes | 105,537 | 0 | 0 |
| List | 134,953 | 0 | 0 |
| All projects (Board lanes) | 76,276 | 0 | 0 |
| Graph (glyph column only, see below) | 73 px | 9 px | 15 px |

- Graph has its own breathing motion, so the whole frame changes in both builds. I compared only the glyph column (x 363–378, all ten nodes): after changes by 73 px, before by 9 px (noise), reduced by 15 px.
- All projects badges: the Active epics overview's Building header glyph (a count cell). Consecutive frames differ by about 6 px each, so it spins. The "repo (N)" lane header has no glyph.
- Idle CPU (one docket process, 60 s, `/proc/<pid>/stat`, 100 Hz ticks, 16 cores; % of one core):

| Case | CPU |
|---|---|
| 10 Building glyphs spinning, window visible (Board lanes, after) | **16.70%** |
| Same view, reduced motion (static, after) | **4.92%** |
| Same view, before build (no spin) | **4.83%** |
| 10 Building glyphs spinning, window hidden (scratchpad) | **0.37%** |

  Each number is one 60 s sample. Spinning adds about 11.8 points of one core over the static view. An earlier run on the overview (one header glyph) gave 14.15%.
- Ux (lanes, before vs after at 200 ms): glyph size, colour and layout unchanged; the glyph reads as a turning ring at a different angle. `ux-lanes.png` is in `/tmp/vfg-r4`.

## Off-screen pause
- **Hidden:** measured. The window's frame loop stops when hidden (0.37% vs 16.70%).
- **Glyph scrolled out of view:** not measured. From reading gpui 0.3: `paint_animated_svg` inserts the sprite whenever the element paints, and `scene_animation_interval` keeps frames flowing while the scene holds any animated sprite. I expect a scrolled-out glyph still to keep the window presenting, so the spin cost stays. Unverified, and I didn't build anything for it this round.

## Merge Danger
- **CPU:** ten spinning glyphs cost about 16.7% of one core against 4.9% static in a visible window. This is the cost of the timed-transform path with its 8 fps cap. Owner decision: accept, or lower the count or cap.
- **Off-screen:** unpaused by my reading (see above).
- **Speed and steps:** 800 ms turn (pi's spinner period, not Herdr's; not measured).
- **Scratch config:** I wrote one config file under my scratch `XDG_CONFIG_HOME` (`/tmp/vfg-r4/config/docket/config.toml`) to open the scratch repo. The brief sanctioned this; the owner-only `docket repo add --owner` was not used this round.

## Review notes
Standards: the glyph change is one branch (`state == Building`) and a helper; Ready, Blocked and Done glyphs are untouched. The tests that can't pass without a frame loop are dropped. Gate passed. No new code this round beyond the reverts.
Spec:
- Only the Building glyph moves. ✔
- Turns in real Board lanes, List rows, Graph nodes, All projects Board lanes and the Active epics overview. ✔ (measured)
- Reduced motion stays still. ✔ (byte-identical to static before frames on Board, List, All projects; Graph glyph column unchanged)
- Bounds don't change while turning. ✔ (box-stability test kept)
- Timeline rows: no glyph in the product; left as coloured text, per the coordinator.
- Herdr's own period: not measured; 800 ms kept (closed).
- Pause when hidden: ✔ measured. Pause when off screen: open (not measured, expected not to pause).
Risk: no persistence, wire-format, public API or shared-config changes in the diff. Concurrency: the animation rides gpui's synced clock. Open: the CPU cost (above) and the off-screen path.

## Remaining work
1. Off-screen pause: measure with a scrolled Board, then decide (owner call on the CPU cost first).
2. Timeline glyph: follow-up ticket if the owner wants one.
3. Herdr period: not measured (closed); say so in the PR.
4. All projects "repo" lane header has no glyph; left as is (not in the Design section).
5. Owner call on CPU: keep 16.7% for ten spinning glyphs, or change count or cap.

## Try it
Native window; no devserve or walkthrough. Scratch preview (not registered, not left running):
- Repo: `/tmp/vfg-r4/repo` (prefix `vfg`, ten Building tickets under `vfg-a`, `vfg-b.1` Ready).
- Config: `XDG_CONFIG_HOME=/tmp/vfg-r4/config` (`docket/config.toml` lists the repo).
- Run: `XDG_RUNTIME_DIR=/tmp/vfg-r4/run XDG_STATE_HOME=/tmp/vfg-r4/state XDG_DATA_HOME=/tmp/vfg-r4/data HOME=/tmp/vfg-r4/home WAYLAND_DISPLAY=wayland-1 /tmp/vfg-r4/docket-after ui` inside the headless sway (`/tmp/vfg-r4/run`), from `/tmp/vfg-r4/repo`. Set `DOCKET_REDUCED_MOTION=1` for reduced motion.
- Capture script: `/tmp/vfg-r4/shoot.sh <binary> <label> <reduced> <outdir>`; CPU: `/tmp/vfg-r4/cpu.sh <binary> <reduced> <visible|hidden> <secs> <label>`.

## Processes and cleanup
- Stopped: all scratch `docket ui` instances (`docket-after`, `docket-before`), the scratch headless sway. I started no `hc` terminals this round, so there are no `hc kill` addresses.
- Left running: the owner's `~/.cargo/bin/docket ui` (pid 3908171), untouched.
- Left on disk: `/tmp/vfg-r4` (repo, config, binaries, captures, vptr tool). `/tmp/vfg-herdr` left alone.
