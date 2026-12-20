# docket-663 round 4

The full Linux gate passed at `f2bdf4d8bcee28d851ba72fa1650bb18c7e07e7a`. All four Mac failures reproduced on Linux and passed after fixture changes. Full native Mac verification on the new head is pending.

## Cause, fix, and verification

| Test | Cause and change | Linux evidence and confidence |
| --- | --- | --- |
| `far_pair_command_carries_two_window_consents_into_independent_stores` | macOS supports this socket transport. Darwin requires the runtime root and its `docket` subdirectory to be owned by the current user and mode `0700`. The fixture created `run/docket` with default directory permissions, so the CLI refused the endpoint before connecting. The fixture creates both directories with mode `0700`; it still requires both window consents and checks the independent stores. | High confidence. Routing Linux through the actual Darwin runtime validator reproduced `Pairing exchange is not available`. Both pairing tests then passed through that same validator. |
| `painted_days_match_the_facts` | The exact RGB assertions expect the dark palette. The fixture allowed the system appearance to choose light colors. It now pins dark before taking bounds and rendering the snapshot. | High confidence. The system-light stand-in returned `0x793d30` instead of `0xe4b4a7`, the exact Mac failure. All day, dot, and ordering assertions passed after pinning. |
| `quiet_timeline_paints_three_shapes_and_retains_exact_event_dates` | The same unpinned palette changed the commit tile color. The test now pins dark without changing the tile, bar, dot, or date assertions. | High confidence. The same stand-in returned `[24, 62, 130]` instead of `[183, 212, 255]`. The test passed after pinning. Both timeline tests also passed with the separate snapshot font changed. |
| `overflowing_list_shows_bottom_handle_and_fitting_questions_shows_none` | The old test read bounds from the Geist-pinned input window and pixels from a new snapshot with native fonts. In the Linux probe, the input question fit but the snapshot had 8 px of real overflow, so its cue was correct. The revised fixture adds 48 px to the viewport and measures both bounds and pixels from the same frame. It now checks that Questions fits and keeps both original pixel assertions. The production cue threshold did not change. | High confidence in the fixture mismatch. The alternate snapshot font reproduced the exact 407 × 565 failure, with 0 px overflow in the input window and 8 px in the snapshot. With the revised fixture, both Geist and the wider font had 0 px Questions overflow and 216 px List overflow. Both themes passed under both fonts. The old native Mac snapshot's exact overflow was not measured. |

The temporary Darwin validator, system-palette, and font probes are not in the branch. Red and green logs are in `t4sd` and `t4sg`. The final native focused run (`t4sj`) passed 2 CLI pairing tests and 21 timeline and scroll tests, including the existing subpixel cue boundary test.

## Review notes

- **Standards.** Reviewed the ticket commits against `9d4c274f` and checked the final diff against `40833877`. Round 4 changes only three test files and uses existing platform and offscreen capture APIs. No open findings.
- **Spec.** The fixes preserve both consent assertions, exact timeline color and date assertions, and the positive and negative cue assertions. Nothing changes in the shipped product.
- **Risk.** No runtime permission policy, pairing protocol, palette, or cue behavior changed. The negative endpoint test still refuses an absent endpoint. The cue test still verifies actual rendered pixels and now checks the fit premise. Native Mac rerun remains open.

## Gate and Mac rerun

Commit `8ba3e84d` contains the round 4 changes. Gate head `f2bdf4d8bcee28d851ba72fa1650bb18c7e07e7a` includes cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583`. From the ticket checkout:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-663 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t4sn` exited 0 with `check_gate docket-663: ok` and `gates fix/docket-663-mac-tests: ok`. `builds/docket-663/gates.json` records the command and head. `docket check` reported `valid: true` with existing warnings. The worktree is clean.

The [round 3 report](report-r3.md) covers the prior fixes. The coordinator confirmed that all four hold in `mac-663-32070e9c`. Rerun the whole suite at the new head:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash scripts/mac/check.sh --full
```

No child agents or scratch windows started. Finished round 4 command terminals: `t4sd`, `t4sg`, `t4sj`, `t4sn`.
