# docket-8oi — approved work waiting for a build slot

Branch `fix/docket-8oi-waiting-for-slot` in `/home/rpmessner/dev/utils/docket-buildlimit`. Implementation `e1fd282c633f933da56fe39b1d92322f670538b0`; integration merges `c30d215`, `43b40db79acd840e8515496f744ff2d708b7cf9c` (includes cl2 and b1a conflict resolution), `29d3b935f7e10a83233bb6c457ab94482bbd98c5` (tested HEAD, includes integration d602dfe). No push, PR, install or ticket closure. The pre-existing untracked ticket in this checkout is untouched. Main ticket claimed; main `docket check` valid, errors empty.

## JSON handoff for skills

- `ready --go --json`: previously unclaimed rows outside `capacity.next` with known liveness get `"pickup":"waiting_for_slot"` and a sibling `"why":"limit_unset"` (no global number) or `"why":"limit_reached"` (global or repo cap, including overflow behind earlier IDs). Other pickups omit the new field. `--unclaimed` excludes these waits. Rank the whole queue before status/type filters.
- `stalled --json`: `"accounted":{"kind":"waiting_for_slot","why":"limit_unset"}` or `"limit_reached"` for the reason. Accounted, not a problem. A dependant can now be `blocked_by` with `reason:"waiting for a slot"` instead of inheriting a stalled root. IDs in `next` remain unclaimed and stalled absent stronger evidence. No new exit code. Herdr unavailable never implies a wait. Pulls can still account for tickets in stalled even though ready/capacity do not read pulls.
- `capacity --json`: `excluded.waiting_for_slot` counts otherwise ready approvals like held/building, including zero. `excluded` stays null without Herdr. No other capacity field changes relative to 0dt plus cl2. No new persisted records or config.
- Window state: `pickup_by_repo` uses `pickup:"waiting_for_slot"`, no overdue warning, `reason:"Set the build limit in Builds."` when unset, otherwise no reason. `stalled` and `stalled_by_repo` omit these problems. No unclaimed wakes until work fits. Board counts waits in Blocked, including project tiles.

## Try it

In the build checkout, run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked pickup_rows`. The offscreen GPUI fixture checks both widths. Compare `target/8oi-base/{board,go}-{658,1198}.png` before with `target/8oi-merged/{board,go}-{658,1198}.png` after. `target/8oi-merged/full-{658,1198}.png` shows the reached limit. Collect captures before retiring the worktree. Look for **Export the weekly report** moving from Ready to Blocked, the Builds prompt, and Go showing **waiting for a slot** without a stalled row or late receipt. The bottom **Set build limit** control opens the existing editor.

For the CLI fixture: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test read --test stalled`. Fake hc, scratch repos and isolated config. No owner limit changed, no desktop windows or terminals launched. Native application; no browser preview, unit, URL, database, seed, walkthrough or recording applies.

## Review against f9ceb0caf65375a5b4fa5c47d771feb2ea2742ed

**Standards:** Extracted CLI pickup preparation and Board wait wording after line-count findings. Pure derived projection; no new lifecycle or lint exceptions. Gate and diff checks clean. No open findings.

**Spec:** Initial table reproduced `unclaimed` instead of `waiting_for_slot`. Verified unset, global full, repo full, room, overflow in priority order and unavailable Herdr; waiting-only stalled reads exit zero. Updated older dispatch fixtures to grant explicit room. After cl2 landed, reconciled its duplicate primary-ID expectation with 0dt and added an unset-limit stopped-turn and dependant case. Existing turn precedence table passes. Inspected both widths. No open findings.

**Risk:** Each command reuses its own live snapshot; the limit remains an observation, not a reservation. Ranking ignores pull reads consistently; review evidence wins for that ticket without reallocating a slot. Existing unknown-liveness and owner wait fallbacks retained. Wire additions above need consumer awareness. No open Critical or Important findings. Integration-only changes outside this ticket were not independently reviewed as new features. Publication, skills handoff and closure remain with the coordinator.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output `target/8oi-gate2.log`. Includes `command_line_contracts`, `build_turns_agree_across_commands`, `pickup_rows`, 306 window tests passing. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (511 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.275s

OK
```
