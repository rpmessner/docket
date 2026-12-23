# Build report: docket-nwi.47

## What changed

`docket contract --json` now lists the capacity, redemption, and stalled fields Dispatch reads. Contract version 1 and its frozen snapshot stay unchanged. Under owner decision `docket-q-659d19e4b869019b`, the v1 snapshot test allows extra launcher fields. Removing or changing a field frozen in the snapshot still fails that check. The README records the rule. CLI output, pickup values, the guard-hook consumer, installer scripts, and Skills files are unchanged.

Commit: `b590a073e098f12b3094d5a5e1134c369272dc58`. The commit hook initially refused the unrelated `docket-yvy` record. The coordinator's records-only PR #520 fixed it; the build fast-forwarded to `5d46e29e23d9241f1d14e561e8f31e67e086d4f7` and committed without a bypass.

## Added fields and Dispatch reads

Paths below are relative to `skills/dispatch/scripts/` at Skills HEAD `a9073920172a5a2fc5170e9a53b4017a67cc1de0`. The existing `ready --go` and `slot ask` lists did not need changes.

| Contract path | Added keys | Read sites |
| --- | --- | --- |
| `capacity` | `launching`, `waiting` | `launch.py:1607` checks in-flight launches; `go-state.py:496` reads waits. |
| `capacity.granted[]` | `admission` | `launch.py:1545–1550` selects enforced redemption and reads the grant pin. |
| `capacity.granted[].admission` | `id`, `target`, `tip` | `launch.py:1529–1533,1549–1551` reads the identity, `:1566` compares the target, and `:2761–2763` reads the tip for `repin`. |
| `capacity.launching[]` | `admission`, `ticket` | `launch.py:1607–1610` matches the ticket and reads its admission pin. |
| `capacity.launching[].admission` | `id` | `launch.py:1610` calls `grant_identity` (`:1529–1533`). |
| `capacity.waiting[]` | `job`, `ticket` | `go-state.py:499–501` suppresses unreported reviews while a `fix_round` waits. |
| `slot redeem` | `launch`, `state`, `ticket` | `launch.py:1562–1564` selects the launch and checks reply state and ticket. |
| `slot redeem.launch` | `admission`, `job`, `ticket` | `launch.py:1563–1565` reads and validates launch context. |
| `slot redeem.launch.admission` | `id`, `target`, `tip` | `launch.py:1565–1566` checks the redeemed pin. |
| `slot redeem --self` | `admission`, `job`, `state`, `ticket` | `launch.py:1560,1563–1565` uses the reply itself as the launch context. |
| `slot redeem --self.admission` | `id`, `target`, `tip` | `launch.py:1565–1566` checks the self-redeem pin. |
| `stalled` | `board`, `finished_epics`, `go_outside_queue`, `needs_attention`, `needs_design`, `parked_holds`, `skipped`, `skipped_builds`, `stale_holds`, `tickets`, `unreported`, `unreported_reason` | `go-state.py:224–231` reads `skipped` and `tickets` on the legacy path; `:559–576,580–592` detects and consumes the board. |
| `stalled.finished_epics[]` | `children`, `id` | `closeout.py:1943–1945` looks up each epic and prints the count; `go-state.py:559–566` validates IDs. |
| `stalled.go_outside_queue[]`, `stalled.needs_attention[]`, `stalled.needs_design[]`, `stalled.skipped_builds[]` | `id` on each | `go-state.py:559–566` validates IDs; `:582` also collects IDs from `needs_attention` and `skipped_builds`. |
| `stalled.parked_holds.*` | `parked_repo`, `ready_to_resume` | `go-state.py:569–576` validates the repo and checks for a return. `*` means each value in the ticket-keyed map. |
| `stalled.stale_holds[]` | `id`, `other_open_ask`, `pull_request_is_the_ask`, `reason` | `go-state.py:386–391,409–412` checks the hold reason and concurrent asks. |
| `stalled.tickets[]` | `accounted`, `id` | `go-state.py:230–236,580–588`; `launch.py:1435–1437,2020–2021` looks up the ticket and its account. |
| `stalled.tickets[].accounted` | `kind`, `reason`, `root`, `terminal`, `why` | `go-state.py:233–236` reads kind and terminal, `:381–385` reads hold reason, `:638–639` reads root and why, and `:587–588` recognizes slot waits by kind. `launch.py:1798,1810` checks kind and terminal for a round. |
| `stalled.unreported[]` | `id`, `report` | `go-state.py:351–354,406,584–585` inspects the report path and filters by ID. |

Docket on the base emits `stalled.slot_waits[]`, the grant and launching row-level `id` fields, and redeem receipt row-level IDs. Dispatch does not read them yet: it derives board waits from `stalled.tickets[].accounted.kind` and uses `admission.id` in its enforced flows. Likewise, `stalled.skipped` is a string array on this base; Dispatch's compatibility path for object entries does not make their keys part of this contract.

## Add after merge

Only add these after their producer lands **and** Dispatch reads them:

- `docket-nwi.34`: `stalled.project_grant_lapses` and `stalled.tickets[].grant_lapses`, each with `count` and `launch_failure_reason`.
- `docket-nwi.44`: date-hold `stalled.stale_holds[].waits_on`, `reset_at`, and `clearable`.
- `docket-nwi.46`: `capacity.paused` (ticket IDs); `owner_paused` is a journal event, not a launcher JSON field.
- `docket-1ph.11`: launcher declaration keys `executable` and `issue_chat`; track the planned `slot launch-failed --reason` argument separately from JSON keys.
- `docket-p9m.19.13`: `capacity.waiting[].held_by`, `ready --go` row `held_by`, and `excluded.held_by_collision`.

Other Dispatch envelopes to consider separately: `show`/`ls`, hold lists, question and step reads, document path/show, pull verdict and body checks, and repo review routing. No expansion beyond the launcher command families in this build.

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test slots capacity_and_slot_ask_keep_the_fields_dispatch_reads` failed with `launcher contract does not list capacity.waiting[]`. The enforced test also failed on `capacity.granted[].admission` before the contract update.
- Green: `cargo test -p docket-core --locked consumer_contract` passed both snapshot tests. One deletes `capacity.running` from the frozen v1 shape and checks rejection. `cargo test -p docket-cli --no-default-features --locked --test contract --test slots --test stalled` passed 111 tests. The wait test deletes `job` from a row returned by the real CLI and checks the diagnostic `capacity.waiting[] no longer reports job`.
- `cargo fmt --all --check`, warning-denied focused Clippy, and `git diff --check` passed. `docket check` in the main checkout returned valid with no errors and 30 unrelated warnings.
- The built `target/debug/docket contract --json` remained at version 1 and contained every omission named in the `sk-xr6.73` partial report. That ticket's checker and declaration were not implemented in its partial build; I did not run a declaration install or claim that cross-repo check passed. After this Docket commit is merged and installed, send its merge commit to the Skills coordinator (`t5c8`) to resume `sk-xr6.73`.

## Review findings

- **Standards:** Fixed Clippy findings by replacing generic JSON values with typed serde projections and renaming a similar binding. No suppressions or protected-file edits. No open Critical or Important findings.
- **Spec:** The owner-approved v1 rule, the old fields, and the new reads within the agreed command families are covered. Deliberately excluded unread and unmerged fields. The Skills declaration rollout is outside this worktree and remains unverified.
- **Risk:** The install minimum and all non-launcher metadata are identical to the frozen v1 snapshot, and no production command serializer changed. Checked by comparing the contract to the snapshot and running the pinned gate, including installer tests. No UI or preview was in scope.

## Final gate

```sh
cd ~/dev/utils/docket
python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.47 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`hc wait t70f` returned exit 0. Output:

```text
check_gate docket-nwi.47: ok
gates feat/docket-nwi.47-contract-fields: ok
```

`builds/docket-nwi.47/gates.json` records exit 0 for that single command at `b590a073e098f12b3094d5a5e1134c369272dc58`. The worktree was clean afterward. Command terminals (all exited): `t708`, `t709`, `t70b`, `t70c`, `t70d`, `t70f`. No test-agent sessions or scratch UI windows were launched.
