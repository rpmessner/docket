# docket-663 round 3

The full Linux gate passed at `32070e9cfd3e90e58654c74b2372b47d44228369`. All four remaining Mac failures reproduced on Linux with stand-ins and passed after fixture-only changes. The native Mac rerun is pending.

## Four fixture fixes

| Test | Cause and fix | Linux evidence |
| --- | --- | --- |
| `guard_registry_paths_follow_the_registry_override_and_stay_absolute` | The OS resolves the current working directory physically. The CLI correctly resolves relative `DOCKET_CONFIG_DIR` from that directory, while keeping an explicit absolute `XDG_CONFIG_HOME` as given. The test now always uses a checkout symlink, asserts the exact physical registry paths and the exact configured XDG path, and still asserts that no directory was created. No guard behavior changed. | A symlinked `TMPDIR` reproduced the physical-versus-alias assertion failure. Both guard tests passed with the fix under the same `TMPDIR`. |
| `an_unreachable_coordinator_gets_no_notice_and_the_grant_stands` | The test truncated the installed fake `hc`, removing its `server status --json` response and bypassing the atomic fixture installer. Missing preflight is sufficient to explain the Mac failure without a race. The test now uses the shared installer with an empty listing and requires a known running count of zero, one grant, and no notice. | Forcing the real Mac preflight on Linux returned `running count unknown`, zero grants, and the same assertion failure. The unchanged probe passed after the fixture fix. |
| `standalone_ticket_ids_use_the_monospace_ticket_style` | The renderer used macOS's system-light palette while the test compared the painted color to the unresolved dark model palette. The test now pins its expected palette before drawing. Font family, size, line height, accent, and row-height assertions stay exact. | Forcing light system appearance on Linux reproduced the exact 658 px HSLA mismatch for `docket-21m`, including the expected dark accent. The fixed test passed under the same light source. |
| `secondary_actions_at_rest` | The test took hit bounds from the Geist-pinned input window, then sampled a fresh snapshot that uses the native UI font on Mac. The snapshots can put the actions at different coordinates. The fixture now reads pixels and bounds from the same rendered headless window. Dark and light edge, fill, and gap assertions remain unchanged, including the remote case. | Giving only the snapshot a different font reproduced the exact 1198 px background samples for both buttons: `[30, 30, 46]` in dark mode and `[239, 241, 245]` in light mode. Both local and remote tests then passed with that probe still active. Confidence is high that the Mac failure is a coordinate mismatch, not an unpainted button. Native confirmation is pending. |

The temporary preflight, appearance, and font probes are not in the branch. Probe terminals: `t4mc` (red), `t4mh` (green). Native focused tests in `t4mm`: **2** guard, **36** slots, and **9** window tests passed.

## Review notes

- **Standards.** Reviewed the ticket commits against `9d4c274f` and checked the final diff against `174e2cda`. Round 3 follows existing test helpers for executable fixtures and offscreen readback. No lint exceptions or open findings.
- **Spec.** All four fixes are test-only. No pixel values or approval assertions were relaxed. Linux passes both the isolated reproductions and the full gate. Full macOS acceptance remains open.
- **Risk.** No round 3 changes to guard output, slot logic, themes, or the screenshot command. The affected pixel test still samples the real renderer, but now gets its coordinates from the same frame. No persistence, wire formats, or public APIs changed.

## Final gate and Mac check

Round 3 commits: `33253545` (guard and slots fixtures) and `5ad11f29` (window fixtures). The passing merge head is `32070e9cfd3e90e58654c74b2372b47d44228369`, with cached integration tip `174e2cda1b23a625041ba1b17da053eeee3c2d6c`.

From the ticket checkout:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-663 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t4mn` exited 0 with `check_gate docket-663: ok` and `gates fix/docket-663-mac-tests: ok`. `builds/docket-663/gates.json` records the command and head. `docket check` reported `valid: true` with existing warnings. The worktree is clean.

The [first report](report.md) records the original six failures. The [second report](report-r2.md) records the BSD `script` fix. Run `mac-663-9f3336ac` passed steps 1–6 and all 41 receipt tests. The four failures from steps 7–8 are covered above. The coordinator has the new head and the command for native verification:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash scripts/mac/check.sh --full
```

No child agents or scratch windows started. Finished round 3 command terminals: `t4mc`, `t4mh`, `t4mm`, `t4mn`.
