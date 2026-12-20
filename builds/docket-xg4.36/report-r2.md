# docket-xg4.36 build report

Outside-epic IDs on the Board now use the same 12 px monospace style as epic IDs. They keep their accent color and 14 px line height. The patch changes no row actions, marks, lanes, or other views.

Commit `d1126b12d0b1525c381b09076849eaeea8ad9db9` on `feat/docket-xg4.36-id-font`. The worktree is clean. The coordinator confirmed integration tip `9d4c274f`; it matches the local integration ref and is an ancestor of the build head. The build's direct SSH fetch was unavailable (`Permission denied (publickey)`).

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc d1126b12d0b1525c381b09076849eaeea8ad9db9

The four approved keys are listed in [`evidence/manifest.json`](evidence/manifest.json). Each has `before.png` and `after.png` in `evidence/compare/<key>/`.

- RED: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window standalone_ticket_ids_use_the_monospace_ticket_style` failed at 658 px: `docket-21m` painted in `Geist` instead of `JetBrainsMono Nerd Font`.
- GREEN: the same command filtered to `input_tests::board_lanes::standalone` passed all three tests. The regression checks the rendered font family, 12 px size, 14 px line height, accent, and 40 px row height at 658 and 1198. The existing tests check row actions and geometry.
- Both native builds passed `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli --bin docket`. The private Sway captures at 658 × 618 and 1198 × 618 matched the approved outside-epic rows pixel-for-pixel in dark and light. The before/after diff was confined to the ID glyphs and the phase of the existing animated lane marks. The titles still lead, the IDs fit on one line, and the accent contrast is 6.98:1 dark and 6.73:1 light. The Pairing button visible in the new captures was already present on the integration tip.
- `git diff --check` and `docket check` passed. `docket check` reported existing ticket warnings, no errors. No scratch window remains. Finished command terminals: `t3ns`, `t3nw`, `t3nz`, `t3p3`, `t3p4`. No fresh agent sessions were needed.

## Review notes

- Standards: Ready. `board/standalone.rs` reuses the existing style helper. The GPUI canvas probe is test-only and sits outside the layout flow. No Critical or Important findings.
- Spec: Ready. Both widths and palettes match the approved rows. Row height, placement, accent, and click behavior are preserved. No Critical or Important findings.
- Risk: Not applicable. No persistence, wire format, API, shared configuration, or concurrency changes. Screen-reader output was not separately exercised.

## Final gate

Ran from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.36 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The ordered gate list contains only `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Receipt: `gates.json`, exit 0 at `d1126b12d0b1525c381b09076849eaeea8ad9db9`.

```text
check_gate docket-xg4.36: ok
gates feat/docket-xg4.36-id-font: ok
```

No build work remains. Publication and approval are with the coordinator.

## Try it

Open any before/after pair from the manifest. Compare `atlas-17` and `atlas-18` under **Outside epics** with `atlas-11` above: the IDs now share the mono font, while the titles, colors, and row heights stay put.

To recreate the after captures from the worktree, run `python3 target/idfont-capture.py target/debug/docket after`. It seeds a disposable file-backed Atlas repo, launches a private headless Sway, writes all four `after.png` files, and closes the window. `python3 target/idfont-compare.py` verifies them against the before captures and approved pictures. This is a native desktop change with no devserve unit, URL, database, browser walkthrough, or video; the brief requires no browser checks.
