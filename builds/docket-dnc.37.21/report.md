# docket-dnc.37.21 — one decision per open ticket

Branch `fix/docket-dnc.37.21-one-decision`, clean at `7ec74377dee83db9b8a4d7b9a98db274fb1c5269`. No push, PR, merge or tracker closure.

## What changed

`crates/docket-core/src/ticket.rs` makes the status and decision private inside `Record`. `Decision` is `Undecided`, `Go(Approval::Own { go } | Approval::Inherited { go_from })` or `Backlog { since, reason }`. The loader combines legacy and common-directory marks, respects migration timestamps, records conflicts separately for check, and resolves inheritance from the nearest marked epic before returning the snapshot. Readers never walk the ancestry to decide approval. Mutating snapshots refresh inheritance. No ticket format change. JSON uses `go` only for a direct mark, `go_from` for the granting epic, and `status: deferred` without either for Backlog.

| Action | Result |
| --- | --- |
| Park | Clear the direct mark and suppress inheritance. Undo cannot regrant a revoked mark. Generic update cannot revoke a direct grant by deferring. |
| Mark go | Grant directly, even if blocked or building. Direct Go on Backlog refuses with “Bring it back first”. The existing Backlog Mark go shortcut reopens and grants under the store lock. |
| Bring back | Reopen without granting. Inherit if eligible, otherwise list as undecided. Undo refuses to overwrite a later approval. |

`docket check` warns about a stored contradiction; Backlog wins. The owner runs `docket go ID --clear --owner` before editing that ticket. Decision 36 in `docs/specs/docket.md` and the README document the behavior.

## Evidence

- `blocked_siblings_and_conflicting_backlog` reproduced the four cases with synthetic test-fax.12, test-irb.2, test-irb.3 and test-djr.10. Before: `([], true)` (no blocked rows, conflicting ticket approved). After: `([test-fax.12, test-irb.2, test-irb.3], false)`. No access to form-engine.
- `open_leaves_have_one_place` generates repos with open, in-progress, parked and closed children, direct and inherited marks, blockers and live labels. Checks exact membership, source and precedence. Separate tests cover empty/container epics, state-table effects, legacy and live grants, conflict warning and repair, Park, Bring back, direct refusal, combined approval and Undo. CLI tests check JSON and that a generic update cannot erase the owner's direct mark.
- `pending_go_clicks` exercised rendered GPUI controls at both widths. Ready, blocked, building: badge 3. Mark all go + Confirm: 2. Mark blocked: 1. Park building: 0. Only one ticket in ready Go. Mark all previously used all waiting rows, which were all ready; it still previews and confirms only ready rows. `mark_waiting` checks the expanded waiting set and rejects changed readiness or content. `foreign_blocker_opens_from_go_and_ticket_reader` covers cross-repo navigation at both widths. Resolved foreign blockers supply titles, unavailable ones keep their repo/ID label.
- Headless GPUI captures at 2× in `/home/rpmessner/dev/utils/docket-decision/target/decision-shots/watch-decisions-658.png` and `/home/rpmessner/dev/utils/docket-decision/target/decision-shots/watch-decisions-1198.png`. Logical-size copies: `/tmp/docket-3721-shots/final-658.png` and `/tmp/docket-3721-shots/final-1198.png`. No desktop window launched. Hyprland before/after: only pre-existing docket PID 3331390. No owner window driven or captured.
- UX critique: entry and flow pass at both widths. The badge matches three actionable rows; Ready precedes Not ready yet. Equal heading weight, muted wait text and identical action colors keep the second group neutral. Minor initial scope ambiguity on Mark all go: added “Ready only” beside it and made the confirmation explicit. Final captures show both actions and wait lines intact, including in the split pane. Body excerpt truncates there as designed.

## Review against 2746532cf1abb56f68b0ad63b903c278dfdcae05

### Standards

No outstanding finding. State-machine skeleton: extended the existing docket-fsm status table and TABLE checks for Park and leaving Backlog. Type-system discipline: removed `Ticket.go`; raw marks are loader/writer inputs, not independent reader fields. No lint or protected-file changes.

### Spec

No outstanding finding. `waiting_go` and `ready --unmarked` list both groups. Go panel/badge, Backlog, graph state/dashboard, board and graph badges, Timeline, ages, List, drawer, history, controls, evidence, CLI display/JSON, batch/triage, holds, steps and wakes read the decision or status accessors. Capacity and model queue already use `ready_go_with_live`; approved pickup, drawer/board badges and graph already use `go_source`, now a decision lookup. No direct raw-field reader left. Codec, CLI argument parsing, status labels and parking-note parsing still recognize the stored spelling `deferred`; hold cleanup still retains raw timestamp evidence, not approval eligibility.

### Risk

No outstanding finding. Dispatch still requires ready and approved. Tests proved blocked approval is not dispatchable, parked work suppresses inheritance, and a contradictory store mark cannot enter ready Go. Review found two write paths: Undo after a later Go and generic deferral of directly marked work. Both failed new regression tests before guards, then passed. Separate ticket and common-directory writes are not crash-atomic; an interrupted conflicting record is masked and reported. No changes to capacity limits, holds policy or epic grant rules. Real owner data and live dispatch intentionally not exercised.

## Verification and commits

`scripts/gate.sh` exited 0. Log `/tmp/docket-3721-final-gate.log`: 405 Rust test passes across invocations (including the boundary rerun), 0 failed/ignored. `docket check` valid, no errors, same pre-existing closed docket-b1n stale-mark warning. `git diff --check` clean. All commit hooks passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (402 tests, 0 expectations)
Ran 10 tests in 0.273s
OK
```

- `0e2ae4cdae94381abd580465e8c3706e1a99fcf9` supplied ticket first
- `4296994c6545f864bb43b1d9397a8da8fc2b491f` decision, writers, readers, window and tests
- `6f12ea817944f259b4244765caf9dd0dd03dcfec` README and spec
- `7ec74377dee83db9b8a4d7b9a98db274fb1c5269` foreign blocker titles and rendered navigation fixture

## Try it

```sh
cd /home/rpmessner/dev/utils/docket-decision
cargo test --locked -p docket-core --test go
cargo test --locked -p docket-window pending_go_clicks
```

Expect 16 Go tests and one rendered test passing. Open the two captures above. In a disposable repo with one ready, one blocked and one live undecided ticket, open Decisions → Go. Expect 3, with “Waiting on …” and “Building” below Not ready yet. Confirm Mark all go: both stay. Mark the blocked one, park the building one: the badge clears, and only the first is in `ready --go`.
