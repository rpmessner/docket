# docket-m2k — ready for coordinator

Branch `fix/docket-m2k-in-review-pickup`, reviewed against `c2ec924e8316dff29ef890cbcac38eb87303b69b`.

- `01e2280732e1935258a5e5228873533effcf21d9` Exclude reviewed work before slot ranking.
- `5c078f20baee54347300de58047424fc8eb3ecf0` Keep held queues offline and preserve window labels.

## JSON handoff for skills (before shipping)

- `ready --go --json`: same array and fields. `pickup` gains `"in_review"` for otherwise unclaimed work with an open pull and no build terminal. Do not dispatch. `pulls_checked` is now true on a successful list (even empty), false on unavailable, failed or skipped reads. No pull number or new `why`. `--unclaimed` excludes these rows.
- `capacity --json`: when `excluded` is an object it gains integer `in_review`, including zero. Null stays null. Reviewed IDs leave `next` before slot allocation; later IDs can move up. No change to running counts or limits.
- `stalled --json`: no shape change. Existing `accounted.kind = in_review` and `pull` stay intact. Reviewed tickets no longer reserve a slot ahead of others. As before, an idle/error/blocked live terminal with an open pull can be accounted for in stalled while dispatch retains the stopped pickup. Running builds remain omitted from ready and counted in capacity.
- Plain `ready` still lists unblocked work without pickup labels. Window branch matches still project `waiting_on_you`. No visual change.

## Evidence

Red: scratch CLI returned `Some("unclaimed")` instead of `Some("in_review")`; with one slot stalled incorrectly gave the following ticket `waiting_for_slot`. Green: `cargo test -p docket-cli --no-default-features --locked --test stalled --test steps` passed 20 tests. Shared fake-gh cases cover branch/body, closed and merged disappearing from the open list, unavailable and malformed reads, live and stopped turns, and slot reuse. Core pickup/stalled tests passed 4/4. Main checkout `docket check` valid, no errors, 34 existing record/claim warnings on final run.

## Standards

Fixed Clippy's wildcard enum rejection in `go/pickup.rs`. Boundary discipline: reuse the existing CLI `stalled::reviews` reader and keep network I/O out of core. No open findings.

## Spec

Fixed the slot disagreement in `account_at`. Reused branch/title/body matching unchanged. Updated both specs. No open findings. PR 186 inspected, not merged; reconcile adjacent pickup/count edits when integrating.

## Risk

Fixed a regression caught by `pull_hold_names_the_pull_without_a_step_until_merged_or_closed`: skip the list when no unclaimed candidate exists. Level 5 proof from the scratch binary: `review_without_terminal_agrees_across_commands ... ok`, `review_frees_the_first_slot_for_the_next_ticket ... ok`, `pull_hold_names_the_pull_without_a_step_until_merged_or_closed ... ok`. Failed reads cannot suppress an otherwise eligible ID. No persistent cache added: the window cache is in memory; eligible CLI queues use stalled's bounded gh read (up to 12 seconds per invocation). Independent snapshots can differ. No live GitHub, owner window or external skills script testing; out of scope. No open critical/important findings.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 after the two fixes. Full output: `/home/rpmessner/dev/utils/docket-inreview/target/m2k-gate.txt`. 644 Rust passes summed across runs including boundary rerun, 0 failures. Scratch question fixture printed missing evidence/recommendation warnings, not compiler warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (648 tests, 0 expectations)
Ran 10 tests in 0.274s
OK
```

No scratch terminals or windows started. Only the pre-existing untracked ticket remains in this worktree. Coordinator owns skills notification, publication and close-out. No push or PR.
