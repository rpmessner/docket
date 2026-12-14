# docket-dnc.37.28 — Timeline rows

Commit `e8591a54eab35e8659d1a30d4d640fba9d8bf692` on `fix/docket-dnc.37.28-timeline-rows`. Ready for coordinator integration. No push, PR, install or ticket closure.

## What changed

`crates/docket-window/src/timeline/view.rs` gives the title a full line and each row a horizontal track aligned with the date scale. The right rail runs through adjacent rows. The old rail ended at the facts strip and the horizontal line was missing when idle was unknown. Position encodes days ago, not status: yesterday is halfway across a two-day range. I kept the encoding because the full-width labeled scale makes that readable and preserves zoom and pan. Note and status markers have stems. Idle and age now read e.g. “idle 12 days, 40 days old” or just “created today”.

**Open for the owner:** should triage have a stale threshold? Per coordinator t1fx's clarification, drop the threshold acceptance item. All rows retain existing hover/selection/focus actions. `ages.rs` orders by effective idle, not file modification time, and defines no threshold. No core changes.

## Try it

After integration open Tickets → Timeline. Compare the 830 px captures below. Wheel over dates to zoom to two days: yesterday's circle should sit on the track under “1d ago”. Hover a row: actions sit below the track, clear of the rail. Click the title to read the ticket. The tradeoff is fewer rows visible at wide widths.

Native GPUI, no browser preview, unit, URL, database, walkthrough JSON or recording. To regenerate the synthetic fixtures and PNGs in this worktree:

```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_PANE_SHOTS="$out" cargo test -p docket-window --locked -- timeline_rows timeline_one_day_at_midpoint
printf '%s\n' "$out"
```

## Evidence

- `evidence/before/` and `evidence/after/`: `658-timeline.png`, `830-timeline.png`, `1198-timeline.png`, `830-two-days.png`. Ages 0, 1, 10 and 40 days. Widths are logical ticket-pane pixels (1198 in an 1843-wide split window). Only headless synthetic data. No desktop windows launched; checked Hyprland clients and runtime directory. Terminals t1hb and t1hv exited 0.
- `crates/docket-window/src/input_tests/pane_pulls.rs`: before, 243 px for the title in a 631 px row and no track at the 1-day midpoint. After, rendered tests check title width, controls, every creation marker, rail continuity, scale endpoints and zoom. All 13 focused Timeline/triage tests passed.
- Main checkout `docket check`: valid, no errors; stale Go warnings on docket-b1n and docket-dnc.42. Pre-existing untracked ticket files untouched.

## Review against 5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a

- Standards: fixed test date arithmetic and lint findings. No open violations, new state transitions or protected files.
- Spec: corrected a 3 px border offset and a selected-row track that blended into the background. Compared before/after at all three widths. No outstanding rendering requirement; stale policy excluded as above.
- Risk: an interim layout intercepted row-center clicks with a triage button. Moved controls below the track; row opening, keyboard triage, undo and scroll restoration tests pass. No persistence, wire, API, shared config or concurrency changes. No open critical or important findings.

## Gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `evidence/gate.log`. Window: 272 passed, 0 failed. Cargo deny: advisories, bans, licenses and sources OK. Final output:

```text
text guard ok (458 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.260s

OK
```
