# docket-dnc.31 — Graph motion

Branch `feat/docket-dnc.31-graph-hum`, commit `5abaf88516a99f50779a09ed1e4c479f0b883839` against `c53b2cddb1a4d52e4fc729b8b27cf6d000205211`. Hooks passed. No push, PR, merge or ticket change.

## Changed

`crates/docket-window/src/graph/motion.rs` holds the mapping, injected clock, per-ID offsets, tuning and GPUI timer. Running cards breathe through a thin ring (3.6 s, 66–90% opacity). Each outgoing route carries a faint 4 px dot to the dependent in 5 s. A go-marked ready card keeps a steady ring. A visible close fades the ring once over 360 ms. Nothing changes card bounds. Graph treats explicit `in_progress` as running even when live labels are available, and still honors live Building nodes. No change to Board or core status rules.

The same GPUI background timer and reduce-motion setting as answer feedback drive the view. One pending timer at most, 66 ms minimum interval; dropped on idle, reduced motion or leaving the view. The screenshot path borrows the live reduced-motion setting rather than scheduling a timer in the headless app.

## Checks

- `docket check`: valid. `cargo test -p docket-window --locked graph`: 14 passed. Tests cover direct/inherited go, timing, phase, path direction, visible close without restart, reduced motion and pending frames in the GPUI session. Timing tests failed on the static implementation before the animation was added.
- `scripts/gate.sh`: exit 0, including all 77 window tests. Tail:

```text
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

text guard ok (185 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.233s

OK
```

- Workshop scratch repo: one in-progress blocker, two dependents, one approved ready task, two closed tasks. Isolated config/runtime/state, workspace 15 silent. The final measurements used `PATH=/usr/bin` in the scratch app so no live Herdr lookup was available. During initial setup the app's own polling had access to hc in the isolated environment; I found a herdr-core socket there and excluded hc from subsequent launches. No core stopped or restarted. No scratch window remains (Hyprland client PIDs checked against `/proc/*/environ`).
- Process CPU, user + system ticks over 10 s, percent of one core, debug builds, no captures during timed interval:

| Graph | Base | Branch |
| --- | ---: | ---: |
| Still | 0.0% | 0.1% |
| One running | 0.0% | 0.1% |

The difference is one clock tick. An inactive workspace can throttle drawing; these numbers do not establish foreground cost. The GPUI test checks timer cancellation independently.

## Evidence

`evidence/` uses `docket ui shot` on stub data. Four PNG frames rather than a recording: no verified silent Wayland window-only recorder for this hidden workspace.

- `full.png`: whole Workshop window, current Omarchy palette.
- `before.png`: baseline; no rings or moving dots.
- `after.png`: cycle start, markers near the source.
- `cycle-2.png`: markers partway along the straight and descending paths.
- `cycle-3.png`: lower marker reaches the turn.
- `cycle-4.png`: both approach their arrows. The green ring stays steady throughout.
- `light-before.png`: Catppuccin Latte baseline.
- `light-after.png`: Latte with rings and moving markers.
- `reduced.png`: Latte with `DOCKET_REDUCED_MOTION=1`; two full shots a second apart had zero different pixels (`magick compare -metric AE`).
- `closing.png`: just closed, blue ring, no flow.
- `settled.png`: same Graph a second later, blue ring gone.

## Standards

Self-review against the base: no blocking findings. Theme colors only, pure paint samples, no new dependencies, lint exceptions or protected-file edits. No input or navigation changes.

## Spec

No missing automated cases identified. Ryan's visual acceptance is outstanding. Try Graph with an active build and dependents: watch the ring and outgoing arrows for five seconds, then switch away. The question for Ryan is whether that reads as quiet work flowing rather than a screensaver. Foreground CPU was not measured on a user-facing workspace.
