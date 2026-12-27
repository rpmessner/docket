## What changed

In `crates/docket-window/src/steps/rich.rs:378`, the single intro note now takes at most the width of the action-count row. Before, a long note moved below the badge but kept its full one-line width and painted past the card. Short notes still sit beside the badge. No changes to step actions, text styles, or record data.

## Evidence

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 0facbc79a2d31efca40fa5d309c570e84896ef60

- [Before/after manifest](evidence/manifest.json), change `docket-m0e/long-note`. I opened the same fictional step in the Review desk in private headless Sway at 658 × 800 and 1440 × 800, both dark. The before images show the note crossing the right border. The after images show all 195 characters, on three lines at 658 and two at 1440. The heading and action badge are pixel-identical within each pair. The figures are matching crops of the native windows.
- Red: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 TMPDIR=/var/tmp /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib step_intro_wraps_inside_card` exited 101. Both rendered regressions failed on `Intro note ... extends outside the card` (local at byte 97, remote at byte 104).
- Green: the same command with `input_tests::wake::steps::rich` as the filter passed all nine tests. The new tests check character positions and line count at 658 and 1198 px through the local step list and the remote step with a gallery. The local test also checks that a short note sits beside the action count. `docket check --json` in the main checkout returned `valid: true` with no errors and six existing tracker warnings.

## Review notes

- Standards: Ready, no findings. The width constraint uses the existing GPUI layout API. The tests observe painted text and card bounds through the existing test probes. No lint exceptions.
- Spec: Ready, no findings. The regression covers both callers of `rich_content`; native screenshots also exercise the Review desk reader, which shares the local renderer. No chrome or controls moved, aside from the card growing to make room for the wrapped lines.
- Risk: No persistence, wire format, public API, shared config, or concurrency changes. Native macOS and a live paired machine were not exercised; the remote check uses a fixture.

## Final gate

Passing HEAD: `0facbc79a2d31efca40fa5d309c570e84896ef60`. The worktree is clean. This is the only commit; nothing was pushed or merged.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m0e --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Terminal `t8rk` exited 0 with `check_gate docket-m0e: ok` and `gates fix/docket-m0e-step-note-wrap: ok`. [gates.json](gates.json) pins the passing HEAD. Format, Clippy, no-desktop build, workspace tests, cargo-deny, lint floor, text guard, script tests and Mac script tests all passed.

## Try it

```sh
python3 /var/tmp/docket-m0e-step-note-wrap/capture.py ~/dev/utils/docket-worktrees/docket-m0e-step-note-wrap/target/debug/docket after /var/tmp/docket-m0e-step-note-wrap/try-it
```

The script seeds a temporary Atlas repo, opens **Verify the sample export**, and writes `after-658.png` and `after-1440.png` under the output directory. Look for the full note above the numbered actions, inside the card border. This is a native window, so there is no preview unit, owner, URL, database, browser walkthrough, or video.

No scratch window or process remains. Scratch command terminals (all exited): `t8q8`, `t8qm`, `t8qn`, `t8qp`, `t8qq`, `t8qv`, `t8qx`, `t8r1`, `t8r3`, `t8r5`, `t8rb`, `t8rg`, `t8rk`. No child agents were started.
