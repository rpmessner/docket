# Condense keeps the Local footer in one row

## Summary

The footer keeps its full controls while the row fits. Condense starts when the row's measured natural width, rounded up, exceeds the window width left after the footer's side insets and borders. The measurement includes the font, controls, chip, gaps, and padding. Long repo coordinator names and stale-address details can still ellipsize as before. They don't force the capacity controls to condense on their own.

Condense shows the Check-ins icon and a short running count. The tooltips keep the full details. Check-ins keeps its keyboard action and has the accessible name `Check-ins`. The stalled chip no longer covers Focus. No Resume control or window minimum was added.

Visual change: docket-xg4.42/start-658-dark: No coordinator and Start coordinator fit beside the stalled chip, with an icon and `1 running` on the right.
Visual change: docket-xg4.42/start-658-light: The same one-row Start layout fits in light mode.
Visual change: docket-xg4.42/epic-658-dark: The epic title, coordinator status, Focus, and the stalled chip fit in dark mode.
Visual change: docket-xg4.42/epic-658-light: The same one-row epic layout fits in light mode.
Visual change: docket-xg4.42/epic-900-dark: The Focus button and stalled chip sit side by side. Check-ins and `1 running` leave room for the epic title and status.

Commits: `0e2af825d0cb8d32b90b258cb7d65d7931b2a7d5`, `e3af2e09ce7a2c748e0b8aced269a70985cd621f`. The worktree is clean. Nothing was pushed.

## Evidence

Captured: 83131006d8cfdb908ba8706aca3f9f0b32d80c18 e3af2e09ce7a2c748e0b8aced269a70985cd621f

[Manifest](evidence/manifest.json): five changes and ten PNGs. Both binaries ran in private headless Sway with fictional Atlas tickets and a fixture Herdr listing. The crops match the picked dimensions and exclude the tab bar. The final window reported `source_sha=e3af2e09ce7a2c748e0b8aced269a70985cd621f` in each session. All owned Sway and Docket capture PIDs exited.

The window tests exercised all 541 integer widths from 1198 through 658, across 12 combinations of coordinator state, stalled chip, and theme. That is 6,492 layouts. The switch test checks adjacent widths where the label disappears, checks that taking the chip away makes the labels fit again at the same width, and opens the icon's popover by keyboard. The 900 px regression failed on the base because the chip crossed Focus. Disabling the switch made the switch test fail because the full row never condensed. The corresponding tests pass with the fix.

At 658 px, the existing ended-coordinator fixture had 249.17 px of wait text in a 174 px slot. The updated test requires a whole short label and the original full tooltip, with the existing coordinator action intact.

### Pixel differences from the pick

`magick compare -metric AE` returned `0 (0)` for all five final After crops against the approved `condense.png` files at `26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b`. There are no differing pixels to explain. The five fresh Before crops also match the picked Before crops at AE 0. At 1198 px the Start and epic crops are unchanged in both themes, also at AE 0.

### Observations below the 658 px test floor

These are observations from the same Start and epic fixtures with one stalled ticket, in both themes. They do not extend the supported range.

| Width | What the footer does |
| --- | --- |
| 600 px | One row. Full Start coordinator or Focus, stalled chip, Check-ins icon, `1 running`, and `Limit: 1` all visible. |
| 480 px | One row. Existing tight labels shorten Start coordinator to `Start` and `Limit: 1` to `Limit`. Check-ins and Focus remain visible. |
| 360 px | One row. The existing Check-ins cutoff hides the trigger. The epic status shortens from `Own coordinator · Live` to `Own coordinator`. Start, Focus, the stalled chip, and Limit are visible in their respective fixtures. |

No new layout rule targets widths below 658. Leave that follow-up to the coordinator.

## Final gate

Ran from `~/dev/utils/docket` in t72w:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The exact recorded gate list contains one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. [Receipt](gates.json): exit 0 on `e3af2e09ce7a2c748e0b8aced269a70985cd621f`.

```text
check_gate docket-xg4.42: ok
gates feat/docket-xg4.42-footer-condense: ok
```

The gate receipt separately records `b07ab20c4ff6bb4f993c153b19775d9c6e2798b8` as the local tracking ref. Before was captured at the brief's pinned branch base, not that tracking ref. No merge was done in this worktree. `docket check` returned `valid: true` with no errors and existing tracker warnings.

## Review notes

- Standards: No open Critical or Important findings. The normal footer reuses the diagnostic footer's max-content probe, without a fixed Condense breakpoint. The probe uses plain labels rather than registering selectable text. The second commit extracts the coordinator sizing text so the renderer stays within the lint limit. Clippy and the full gate pass.
- Spec: The first full gate found that a long coordinator name at 1198 px and a stale address at 1000 px made the capacity labels condense too early. Fixed in `crates/docket-window/src/connection.rs`. Both original tests, `coordinator_label_fits` and `two_tickets_one_build`, now pass. The final five captures still match the pick, and the 1198 px captures stay unchanged. No open in-scope findings.
- Risk: No persistence, wire format, public API, shared configuration, or concurrency changes. No screen-reader session was run. The accessible name is set on the existing trigger, and keyboard operation was tested in the window fixture.
- No child agents or interactive test sessions were started. Native capture terminals: t718, t71j, t728, t72v. Gate terminals: t729 (initial failure, [log](gate-fail-1.log)), t72w (pass). All exited.

## Try it

Open [the 900 px before crop](evidence/epic-900-dark-before.png) and [after crop](evidence/epic-900-dark-after.png). In the after crop, Focus sits fully to the left of the stalled chip. The Check-ins icon, `1 running`, and Limit sit on the same row. In the app, Tab to the Check-ins icon and press Enter to open the usual popover.

This is a native app. No preview unit, owner, URL, database, or browser walkthrough applies. The fixture and recording command are in `.pi/capture-footer.py` in the worktree. For a fresh private capture from that checkout, run `python3 .pi/capture-footer.py target/debug/docket .pi/try-footer dark epic 1 1198 900 658`. The script seeds the temporary Atlas repo, records those widths, and closes its own native window and compositor. The final captures are in `evidence/`; no preview is left running.
