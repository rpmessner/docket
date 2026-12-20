# docket-nwi.29: Keep Go when a task parent closes

## Changed

Kept the Go children already received through their parent. The approval still comes from the same marked epic, and `go_from` stays the same. The bug was in eligibility, not inheritance: the queue rejected a child when its immediate parent closed. A closed task now stops blocking dispatch, but it cannot grant Go. There is no reparenting or new approval record.

`docket ready --go`, `docket capacity`, and the window's slot ranker all read `Repository::ready_go_with_live`. Explicit Go, Backlog, holds, open dependencies, and the closed-epic boundary still apply. `docket check` now warns for each open or in-progress child of a closed non-epic parent. The warning does not invalidate the checkout.

As agreed, the window may show more approved rows, occupied or granted slots, and changed queue positions or grant badges. Existing approved children now compete for the same slots as other approved work. No rendering or layout changed. Plain `docket ready` and the Board/Graph work-state rule are unchanged.

## Evidence

- Red: `children_keep_inherited_go_and_slots_after_their_task_parent_closes` found both children with `go_from: test-1` and `pickup: unclaimed` before closure, but `[]` afterward. `check_warns_about_open_children_of_closed_tasks` returned no closed-parent warnings before the warning change.
- Green: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test stalled --test write` passed 56 tests. After closure, both children keep their original pickup and Go source. Capacity grants both children and `ready --go` reports those grants. Direct Go replaces inherited Go, a hold prevents a grant, and Backlog removes the other child. Closing a directly approved task does not approve its unapproved child.
- `docket check` in the main checkout returned `valid: true` with no errors and existing advisory warnings.

## Review notes

- Standards: fixed the sole finding, Clippy's `too_many_lines` on the CLI regression, by separating fixture setup from the assertions. No open findings.
- Spec: the CLI fixture covers the reported hierarchy, the two pickups, and their eligibility in the shared ranker. The warning test covers open and in-progress children and excludes closed, deferred, indirect, and closed-epic cases. No open findings.
- Risk: eligibility cannot create an approval. The no-grant and pickup tests run the production CLI and prove that guard. The shared ranker still writes the existing slot-history format and honors existing limits. No open findings. No live window inspection was run; the brief called for CLI coverage of the shared rule, not a visual check.

## Commits and final gate

- `134d35b8` Keep approved children dispatchable when a task parent closes
- `40471667` Separate the closed-parent fixture from the slot assertions

The cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` was already an ancestor. Passing HEAD: `40471667f9a82568858e5bea2749b3ec7a8e650a`. No remaining build work.

From `~/dev/utils/docket`, in Herdr terminal `t4ys`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.29 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.29: ok
gates fix/docket-nwi.29-closed-parent-go: ok
```

Exit 0; `builds/docket-nwi.29/gates.json` records the exact gate and passing HEAD. The first gate, `t4yr`, failed Clippy before the test split. No fresh pi test sessions or scratch windows were started.
