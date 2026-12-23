# docket-p9m.19.15 build report

Commit: `78e1d96ff059c53f020125566732100f40c41286`.

## What changed

`ready --go`, capacity and stalled accounting now recognize a ticket’s build review by its PR branch or `Tickets:` line. A changed ticket file, title mention or prose mention does not put the ticket in review. A records PR carrying a ticket file no longer prevents that ticket from getting a grant. The merge guard’s `records_only` rules and collision footprints are unchanged.

## Evidence

- **Red:** Ran `cargo test -p docket-cli --no-default-features --locked --test slots` with each new test name as the filter. Both `a_ticket_carried_by_a_records_pull_is_grantable` and `a_build_pull_reviews_only_its_named_ticket` reported `in_review` where the carried ticket should have been `unclaimed`. The build PR test reached that failure after confirming the branch ticket was `in_review`.
- **Green:** `cargo test -p docket-core -p docket-cli --no-default-features --locked --lib --test slots --test stalled` passed. The regression tests saw an actual grant for the records-only case and confirmed that a build PR reviews its named ticket, by branch or by `Tickets:` line, without reviewing the ticket file it carries. The collision evidence regression and the default collision model test also passed.
- `docket check` in the main checkout returned `valid: true` with ticket housekeeping warnings.

## Review findings

- **Standards:** Reviewed the diff against `789724f366defaddba99ff5bf38ef57c21681bc4`. No open findings. The first gate caught a duplicate `#[test]` left after deleting an obsolete core test. Removed it and reran the forge tests with warnings denied (3 passed) before amending.
- **Spec:** All three pickup cases are covered at `ready --go --json`; the records case also asserts a grant in `capacity --json`. No open findings. No window changes were in scope.
- **Risk:** The same forge response still feeds the separate collision roster, and the display helper keeps its legacy fallback. The slot fixtures, collision checks and window build passed. No changes to persistence, forge request fields or CLI JSON shape. No live forge or exhaustive collision search was run; the regression uses the fake forge, and the collision admission and footprint rules were not changed.

## Final gate

From the main checkout:

```sh
(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

`check_gate docket-p9m.19.15: ok`  
`gates fix/docket-p9m.19.15-records-review: ok`

Exit 0; `builds/docket-p9m.19.15/gates.json` records the single command on `78e1d96ff059c53f020125566732100f40c41286`. The first run’s duplicate-attribute failure is in `builds/docket-p9m.19.15/gate-fail-1.log`. The worktree is clean.

No remaining build work. Publication is with the coordinator. Command terminals exited: `t6y1`, `t6y3`, `t6y5`, `t6y6`, `t6y7`, `t6yh`, `t6yk`. No interactive test sessions or previews were started.
