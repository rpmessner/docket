# docket-vfg report

## Summary
The Building glyph turns in place: a timed SVG rotation in the shared `state_mark_colored` helper, so Graph, Board, List, Timeline, drawer and the breadcrumb count all share it. Other states, colours and sizes are unchanged. Rotation doesn't change layout. Under reduced motion gpui draws the starting pose, so it stays still.

Two named constants in `crates/docket-window/src/theme/widgets.rs`:
- `BUILDING_TURN` = 800 ms per full turn (unchanged).
- `BUILDING_FPS` = **8** frames per second cap, via `TimedTransformation::with_max_fps`. This is the lowest step measured. 12 fps is one line away (see CPU).

**Result: the spin is still not within 2× of static.** Visible spin at 8 fps costs 27.2% of a core against 7.9% static (about 3.4×). Per the coordinator's rule I stopped at 8 fps and did not try anything bigger. The frame cap saves about 2.4 points of a core per fps, but a large fixed cost remains. Owner's call on the next step (see Proposal).

The speed caveat is unchanged: 800 ms comes from pi's in-pane spinner, not Herdr's sidebar indicator, and the owner judges it in the PR. Smoothness at 8 fps (100 ms steps) is **not assessed visually**.

## Commits (branch feat/docket-vfg-spinning-glyph)
- `3f1d4a9a` feat(window): Building glyph turns at the sampled working cadence
- `0e690220` test(window): Building glyph keeps its box while turning and under reduced motion
- `859de6bb` Merge commit 'cb517707' (the moved tip, merged cleanly)
- `18d53f96` perf(window): cap the Building turn at 8 fps

## CPU (headless sway, own XDG dirs, sandbox HOME; window CPU = utime+stime over 60 s)
Setup: 10 Building cards on the Board. A stub `hc` on PATH reports ten live working terminals, because Herdr builds aren't available in this sandbox.

| Scenario | Frame cap | % of one core |
|---|---|---|
| Spin, visible (earlier, uncapped) | none | 68.1% |
| Spin, visible | 12 fps | 36.6% |
| Spin, visible | **8 fps** | **27.2%** |
| Static (reduced motion), visible | — | 7.9% |
| Spin, minimised (scratchpad) | uncapped (earlier build) | 2.6% |
| Spin, other workspace | uncapped (earlier build) | 3.4% |
| Spin, whole window moved off the output | 8 fps | 2.8% |

Read-out:
- The cap helps, roughly linearly: about 2.4 points per fps (uncapped 68 → 12 fps 37 → 8 fps 27). The fixed part at 8 fps is about 8 points of the spin cost, so the rest is per-frame redraw.
- 2× static would need about 16% spin, which the cap alone doesn't reach at 8 fps. Going lower would make the turn visibly choppy.
- Hidden windows pause: minimised and off-output fall to near idle. Off-output is at 2.8%.

**Clipped case (Board scrolled so all ten Building cards are off screen): not measured.** The Board list's own scroll controls didn't respond to the inputs I could send here. Page Down, arrow keys, drag on the list and a drag on the scroll handle did nothing, and sway can't send wheel events. I did not force a different scroll path. The closest measurement is the off-output row above, which is a different case: the window is off the compositor's output, but gpui still lays out and paints it. The gpui rule that fully clipped sprites are dropped from the scene is still unverified in-app.

## Pictures
- Pose math is unchanged by the cap (`with_max_fps` only changes the presented frame interval), and the captures pin the glyph at fixed angles through a `cfg(test)` seam that bypasses the timed transform. So the poses don't change and I did not re-take the four frames.
- Earlier set (20 entries) is still in `evidence/manifest.json`, with the scratch test kept as `evidence/vfg_shots.rs.txt`. The seam is reverted, and the worktree is clean.
- UX critique from the previous round still holds: the moving Building arcs are the intended signal; the light-theme colour reads; a pre-existing breadcrumb truncation at 658 px is out of scope.

## Proposal (not built)
- If the owner accepts a 12 fps cap, change `BUILDING_FPS` to 12 (36.6% spin, about 4.6× static).
- To reach about 2× static, the spin needs to stop repainting the whole window. Options, for the owner to pick: a shared turn that only runs while a Building glyph is on screen and inside a visible content region, or a rotation that doesn't repaint the window at all. Both need design work, so I haven't built them.

## Tests and gates
- `cargo test -p docket-window building`: 3 passed (turn is a real 800 ms animation; Building row bounds unchanged while turning and under reduced motion; 8 fps constant).
- Locked closeout gate, from the main checkout, as the brief says. The first attempt at `18d53f96` failed in `scripts/test_agent_user.py::UndoTests` (`refusing undo while agent has running processes`): the agent user's `dbus-daemon` and `gnome-keyring-daemon` processes (started 01:18–01:24, owned by user `agent`, PPID 1506) are not mine and were still running. I left them alone. The log is `builds/docket-vfg/gate-fail-1.log`. The retry at the same HEAD passed: `gates feat/docket-vfg-spinning-glyph: ok`.
- `gates.json`: base 44217cb9, tip `18d53f96`, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 (06:37 UTC).

## Review notes
- **Standards:** one shared helper; both constants named and commented; `cargo fmt` clean; gate clippy clean.
- **Spec:** only the Building glyph moves; colour, size and layout unchanged; reduced motion honoured.
- **Risk:** the spin still costs about 27% of a core at 8 fps against 8% static (above). The clipped case isn't measured. No persistence, wire format, public API or shared-config change.
- **Open:** owner decision on the cap value (8 or 12) and on the next step toward 2× static; the speed judgement in the PR; the clipped-case measurement.

## Remaining
- Clipped-case measurement (not reached with the inputs available here).
- Owner's decisions above.

## Try it
Not applicable: docket is a native window. No preview or walkthrough.

## Terminals and sessions
- No child agent sessions started; no hc terminals started or killed.
- Sandbox sway and sandbox `docket ui` stopped. Files are under `/tmp/vfg-cpu/`.
- Left alone: the owner's Hyprland docket window (pid 1569062, `/run/user/1000`) and another `sway -c /dev/null` process, neither mine. Also the `agent`-user daemons above.
