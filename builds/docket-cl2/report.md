# docket-cl2 — build complete

Branch `fix/docket-cl2-done-turn-not-building` fast-forwarded to integration `4cd4dfc` before the gate. Commits `d477acad521d549443ecec67fe44cd56426c66be` (code and tests), `259085cfa5417fb3134a99b9a6ee6d9d8475f23e` (spec and README). No push, PR, merge to integration or ticket closure. The pre-existing modified cl2 and untracked akf ticket files in the build checkout remain untouched. Main checkout: claimed cl2; `docket check` valid, no errors.

## JSON handoff to skills coordinator

`stalled --json` → `tickets[].accounted.kind` and `ready --go --json` → `pickup` (also window `pickup_by_repo`) add the same three values:

| Native live status | kind / pickup | Action |
| --- | --- | --- |
| done or idle | `turn_ended` | Check for a report and close out or resume |
| blocked | `build_blocked` | Inspect what the build needs |
| error | `build_error` | Inspect failure |

**Stop hook: treat all three as unaccounted alongside `stalled`.** Their accounted object has `terminal`, not `root`/`why`; the row ID is the root. Dependants remain `stalled` with that root. Don't dispatch another build. `capacity.excluded` adds matching keys when nonzero; these tickets don't enter `next` or `--unclaimed` or consume slots. `building` now requires a working terminal or the compatibility fallback for missing/unrecognized status. Running builds still don't appear in ready. Hold fallback without a live build is unchanged. Finished terminals and `scratch=1` are ignored even with a ticket label (also fixes docket-0dt double counting); normal evidence then applies, possibly `stalled` / `unclaimed`. No other new wire values. Herdr failure stays unknown (`skipped`, unknown explanation, null capacity counts), not zero.

## Verification

Reproduced before patch: `done docket-dnc.37.3` returned `building`, expected `turn_ended`. After: `tests::build_turns_agree_across_commands` passed all 11 fake hc rows across the three JSON commands in a scratch repo. Core `terminal_priority_is_per_ticket_not_listing_order` passed for overlapping labels, terminal address, pickup and stalled classification. Running beats error, blocked, then ended; each running terminal counts once. Window `input_tests::wake::ended_turn_on_go_and_board` passed both widths. No real Herdr tests, desktop windows or scratch terminals started.

## Standards

Against `9d4d3e0e4c5545cfc102b95350955d682f2bbca2...HEAD`: fixed error-hiding default in `lib.rs` and oversized `output::tickets` by matching failed reads and moving observations into Facts. Closed Turn table projects one snapshot; no new persisted lifecycle, dependencies or lint exemptions. No open findings. Integration-only Navigation docs/ticket changes excluded from authorship.

## Spec

Fixed unavailable Herdr reporting “no build” and ensured narrow Board captures open the ticket card, not just the epic tile. Go shows the terminal and reason under Stalled. Board labels the card in its normal non-building lane. No open findings. Sibling hold/epic rules outside scope.

## Risk

Fixed refresh when status changes but running labels don't, and kept stopped builds out of unclaimed wake/dispatch. CLI matrix proves a released slot does not redispatch its ticket. Rust consumers of `Snapshot::ticket_terminals` and `Evidence.terminals` now use Build and optional evidence; workspace gate passed. No persistence/config changes. External Stop hook/dispatch not edited or tested per brief: coordinator must relay the JSON changes above. No other remaining build work.

## Try it

In `/home/rpmessner/dev/utils/docket-doneturn`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test stalled build_turns_agree_across_commands
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_WATCH_SHOTS="$shots" cargo test --locked -p docket-window ended_turn_on_go_and_board
ls "$shots"
```

Headless GPUI, made-up alpha/test-1.1. Before `/tmp/cl2-before/`, after `/tmp/cl2-final/`: `watch-{go,board}-{658,1198}.png` in each. Before: Builds 1; after: Builds 0, 1 stalled, “t55 finished its turn, not closed out” on Go and “turn ended” on Board. Earlier `/tmp/cl2-after/` also shows the narrow epic overview for comparison. Native app: no web unit, URL, preview owner, seed database, walkthrough or video.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output `/tmp/docket-cl2-gate3.log`; no warnings or failures. Excerpt:

```
test result: ok. 296 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.09s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (491 tests, 0 expectations)
Ran 10 tests in 0.278s
OK
```

## Round 2

Commit `623926f` on the same branch. Fetched and merged `origin/feat/docket-dnc.37.3-split-desk` (already up to date at `4cd4dfc`). No new JSON names. This ordering supersedes round 1: **running build first, then existing waits and reviews, then non-running terminal evidence**. The combined table in `docs/specs/docket.md` decision 39 lists each reader's order and fallbacks. No changes to hold aging or target validity.

Round 1 was wrong: before fixing it, the new done + question case returned `turn_ended` instead of `asked`. Now a linked question, owner step or owner hold (`asked` because owner holds project an open step) gives `waiting_on_you` pickup. A ticket hold gives `held` in both. Even an `in_progress` claim with a hold cannot mask a stopped terminal's wait. Working still wins over every wait.

**For the skills coordinator:** `stalled` already reads PRs. An open PR matching the ticket's branch gives `in_review` instead of any of the three stopped kinds; the coordinator can stop. The window shows `waiting_on_you`. `ready --go` and `capacity` remain offline (`pulls_checked: false` on ready), so with a PR alone they still show/exclude the stopped kind. Use `stalled` for the stop decision, not ready pickup. Check `skipped` if the PR read failed. No skills changes made.

Verification: `build_turns_agree_across_commands` now exercises 31 combinations (11 original plus 5 waits × done, blocked, error, working), including an exact branch match with no ticket match in title/body. The existing body-only PR fixture still runs. Headless `ended_turn_on_go_and_board` adds the PR after a stopped turn and confirms zero stalled and `waiting_on_you`. Captures `/tmp/cl2-r2/watch-review-{658,1198}.png` show Board and, at 1198, Go with PR #7. Reuse the Try it commands above.

Review: Standards — fixed a similar-name warning in the test after Clippy stopped the first gate attempt. Spec — fixed the precedence failure and documented the offline distinction. Risk — the tests cover both regained accounting and no duplicate dispatch; external skills remain outside scope. No open build findings. `docket check` valid; `git diff --cached --check` clean before commit. Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exit 0, no warnings or failures. `/tmp/docket-cl2-round2-final.log`: advisories, bans, licenses and sources OK; lint floor 68 entries/6 crates; boundary OK; text guard 491 tests/0 expectations; Python 10 tests OK.

## Round 3

Merged integration `ef44121` into `623926f` as `0e5e57f89057abdb44b7f9ead0b163325ebb2a0f`. Resolved all four conflicts. Working builds still win. Questions, steps, holds and known reviews precede stopped-terminal kinds. An owner hold retains its instruction and `waiting_on_you` pickup even for `in_progress`, without the stale-claim label. At exactly 60 minutes a re-scope hold remains held; strictly later `stalled` gives the hold reason and propagates the stall. No new JSON values. Decision 39 has the single precedence table. The s2p Go section is retained.

Focused verification: CLI stalled suite 6/6 including the 31-case matrix and `trial_is_waiting_not_an_idle_claim`; core stalled suite 3/3 including fow's fake clock. Added two interactions to the aged-hold test: `done` keeps the aged hold as the stall reason and excludes dispatch, `working` wins. Rendered test passed; regenerated and inspected `/tmp/cl2-round3/watch-{go,board,review}-{658,1198}.png` (overview `/tmp/cl2-round3.jpg`). Try it with the same commands above.

Gate ran once: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exit 0, `/tmp/docket-cl2-round3-gate.log`. Window 299 passed, 0 failed including `new_backlog_decisions`; advisories, bans, licenses, sources, lint floor and boundary OK; text guard 499 tests, 0 expectations; Python 10 tests OK. `git diff --check ef44121...HEAD` clean and worktree clean. Main `docket check` valid without warnings. The worktree commit hook separately warned about existing Go marks on eight Backlog tickets (0dt, e7x, ftn, gsm, lqi, mko, v4f, vpx); no owner records changed.

Review: no unresolved standards, spec or integration findings. No desktop windows or terminals started. No push or PR.
