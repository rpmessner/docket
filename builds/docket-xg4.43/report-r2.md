# Copy sits beside the marks on compact Board cards

## Summary

Copy moves before the ticket ID on compact Board cards. It still appears on hover, and clicking it copies the ID without opening the card. The title follows the ID without an empty row. Cards keep their text, marks, and lanes. The wide header keeps Copy after the ID.

Visual change: docket-xg4.43/board-658-light: Copy is hidden at rest, and the title sits directly below the ID. The ID on atlas-1.8 stays about 13 px lower than its neighbors, as pictured in Beside marks.
Visual change: docket-xg4.43/copy-revealed-658-light: Hover reveals Copy in the top row beside the Ready and approval marks.
Visual change: docket-xg4.43/board-1198-dark: The wide layout is unchanged. Only the animated Building ring differs between captures.

Commits: `91037bfea0a88e07ecfac25327a3be7bc2005ef1` and `be03a1054232f46f24eaf5cb42faa6fdec6076b5`. The worktree is clean. Nothing was pushed.

## Evidence

Captured: be9deae9899fab3ef73b23dd4bbf610a43538ae1 be03a1054232f46f24eaf5cb42faa6fdec6076b5

[Manifest](evidence/manifest.json): three pairs of native crops from private headless Sway. The base and final binaries rendered the same fictional Atlas repo. The capture script verified each window's PID, source SHA, focused Board, and dimensions. All capture processes exited. The only Docket window on Hyprland belonged to the normal session.

The rendered test `cargo test --locked -p docket-window input_tests::wake::pickup_rows -- --exact` failed on the base. At 658 px the title began at y=312.5 and the ID at y=272.5, exceeding the test's 22 px limit. The same test passes with the fix at 658 and 1198 px. It also checks placement and verifies that Copy writes the ID to the clipboard without changing the selection. The Board-focused suite (`cargo test --locked -p docket-window -- input_tests::wake::pickup_rows input_tests::board_lanes`) passed 29 tests. `docket check --json` in the main checkout returned `valid: true` and no errors, with existing tracker warnings.

### Pixel differences from the pick

`magick compare -metric AE` compared each final After with its pinned `beside-marks.png` at `4f0490e40bc136239d77acdd4c701e406576f537`. The RGB differencing bounds fall entirely within the animated Building ring on atlas-1.3. The card body, text, marks on the other cards, and Copy button match the pick. The wide Before and After also differ only within that ring.

| Change | AE output | Differing RGB pixels | Bounds in crop |
| --- | --- | ---: | --- |
| `board-658-light` | `8.47712 (0.000160479)` | 60 | x=139 to 150, y=9 to 20 |
| `copy-revealed-658-light` | `4.7451 (8.98284e-05)` | 60 | x=140 to 150, y=9 to 20 |
| `board-1198-dark` | `4.11373 (8.44361e-05)` | 57 | x=247 to 257, y=11 to 22 |

## Final gate

Ran from `~/dev/utils/docket` in `t764`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.43 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact recorded gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. The [receipt](gates.json) records exit 0 at `be03a1054232f46f24eaf5cb42faa6fdec6076b5`. Its `base` is the local tracking ref. The Before captures use the brief's pinned branch base.

```text
check_gate docket-xg4.43: ok
gates fix/docket-xg4.43-card-gap: ok
```

## Review notes

- Standards: The first gate rejected unchecked pixel addition in the rendered test ([log](gate-fail-1.log)). Replaced it with the suite's saturating integer pixel arithmetic. No open Critical or Important findings. The production change reuses the existing Copy control and adds no lint suppression or prototype switch.
- Spec: No open findings. The two 658 px states match Beside marks apart from the ring animation. The 1198 px header stays in place. The rendered test checks that the title follows the ID and that Copy does not open the card.
- Risk: No changes to persistence, wire formats, public APIs, shared configuration, or concurrency. No native keyboard-focus or forced-colors check was run. The existing hover, focus, and clipboard code paths are unchanged.
- No interactive test sessions or child agents were started. The build and gate terminals `t750`, `t755`, `t75b`, `t75d`, `t75k`, `t75m`, `t75q`, `t75t`, `t75w`, `t761`, `t763`, and `t764` all exited. No implementation work remains.

## Try it

Open the [658 px before](evidence/before-copy-revealed-658-light.png) and [after](evidence/after-copy-revealed-658-light.png) hover crops. On **Export the weekly report**, Copy moves from the gap below the ID to the row beside the marks.

To capture the native Board again, run this from the build worktree. The script seeds a temporary Atlas repo, records both widths, and closes its own window and compositor.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_SOURCE_SHA=be03a1054232f46f24eaf5cb42faa6fdec6076b5 /usr/sbin/mise exec -- cargo build --locked -p docket-cli
python3 .pi/scratch/capture.py target/debug/docket be03a1054232f46f24eaf5cb42faa6fdec6076b5 .pi/scratch/try-it
```

No devserve unit, URL, database, browser walkthrough, or video applies to this native window. The PNG recording is in `evidence/`. No preview is left running.
