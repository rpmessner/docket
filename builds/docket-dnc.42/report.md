# docket-dnc.42 — stalled Go tickets

Ready for coordinator review. `feat/docket-dnc.42-stalled` at `1874ea8`, clean, not pushed. Base `43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6`. No owner records, coordinator controls, lint settings or hooks changed. No Stop hook or wake added.

## Try it

From a checkout with tickets, use the worktree binary (not installed over docket):

```sh
/home/rpmessner/dev/utils/docket-stalled/target/debug/docket stalled
/home/rpmessner/dev/utils/docket-stalled/target/debug/docket stalled --json | jq '{skipped, stalled: [.tickets[] | select(.accounted.kind == "stalled")]}'
```

In a terminal expect groups and a final count. As with other data commands, a pipe defaults to JSON. Successful reads exit 0 even for stalls; invalid arguments or failure exit 2. A hook should inspect `skipped` before treating absence of evidence as definitive. For an offline replay, from this worktree run `cargo test --locked --no-default-features -p docket-cli -p docket-core --test stalled` (five tests) and `cargo test --locked -p docket-window stalled_go_group` (both widths).

## Decision and evidence

Decision 39 in `docs/specs/docket.md:595`; README usage at `README.md:212`. `crates/docket-core/src/stalled.rs` is a pure projection, not a new lifecycle. Type-system discipline: one `Accounted` enum, not competing flags. State-machine skeleton: no new event transitions; reuse the hold retention evidence and existing Go navigation. First match wins for each nonclosed non-epic Go ticket, including inherited Go.

| Precedence | Enum | Evidence |
|---|---|---|
| 1 | `Building { terminal }` | Live ticket label, including comma-separated IDs |
| 2 | `Asked { id }` | Open question, then open owner step (including the existing owner-hold step view) |
| 3 | `Held { reason }` | Active hold; the CLI does not retire expired files |
| 4 | `InReview { pull }` | Open PR number; exact ticket mention in head, title or body, not changed files |
| 5 | `BlockedBy { ticket, reason }` | At least one open blocker, all accounted for. Backlog counts. Show the first blocker. |
| 6 | `Stalled { root, why }` | First unaccounted blocker or no visible action. Propagate root, name immediate blocker. |

Closed blockers ignored. An undecided blocker has no Go. No alternate backlog rule recommended. The iterative walk visits each dependency once per resolution and guards cycles; the loader also rejects invalid local cycles. Foreign edges expose status, not another repo's steering. Closed and deferred are known; other foreign waits report unknown progress rather than inventing Go or a live build. The window uses its existing observations; CLI uses the same bounded open-PR request (up to 1,000, 12s) and Herdr snapshot. Offline reads can overcount stalls.

## December fixture

Actual PTY output with both optional readers unavailable (`/tmp/dnc42-evidence.log`):

```text
Pull request read skipped.
Terminals were not read.
docket-dnc.37.3 Land integration — no build, open question, owner step, hold or pull request
  docket-dnc.39 Refresh index — blocked by docket-dnc.37.3, which is stalled
  docket-dnc.40 Update view — blocked by docket-dnc.39, which is stalled
  docket-dnc.41 Review queue — blocked by docket-dnc.40, which is stalled
  docket-dnc.42 Publish — blocked by docket-dnc.41, which is stalled
  docket-dnc.43 Verify release — blocked by docket-dnc.42, which is stalled
docket-dnc.38 Choose an owner — no build, open question, owner step, hold or pull request
7 stalled
```

```json
{"tickets":[
{"id":"docket-dnc.37.3","title":"Land integration","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"no build, open question, owner step, hold or pull request"}},
{"id":"docket-dnc.38","title":"Choose an owner","accounted":{"kind":"stalled","root":"docket-dnc.38","why":"no build, open question, owner step, hold or pull request"}},
{"id":"docket-dnc.39","title":"Refresh index","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"blocked by docket-dnc.37.3, which is stalled"}},
{"id":"docket-dnc.40","title":"Update view","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"blocked by docket-dnc.39, which is stalled"}},
{"id":"docket-dnc.41","title":"Review queue","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"blocked by docket-dnc.40, which is stalled"}},
{"id":"docket-dnc.42","title":"Publish","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"blocked by docket-dnc.41, which is stalled"}},
{"id":"docket-dnc.43","title":"Verify release","accounted":{"kind":"stalled","root":"docket-dnc.37.3","why":"blocked by docket-dnc.42, which is stalled"}}
],"skipped":["Pull request read skipped.","Terminals were not read."]}
```

`jq` over the fixture outputs: for each of `held`, `asked`, `building` (recorded t8), `in_review` (fixture #7), five `blocked_by` and one stalled (the lone ticket). The CLI tests also check precedence, owner steps, expiry without deletion, wrong arguments, and no false prefix match. Core tests cover inherited Go, epics, mixed blockers, Backlog, closed blockers and missing foreign observations. Red first: missing core module and unknown CLI command, then green.

## Window and UX critique

GPUI headless captures at logical widths [658](/tmp/dnc42-final-shots/watch-stalled-658.png) and [1198](/tmp/dnc42-final-shots/watch-stalled-1198.png), 2x. Inspected both; final rerender byte-identical. No desktop window opened. Hyprland check: only PID 924874, not a scratch runtime. `ui state` has `stalled[path]` rows and `stalled_by_repo[path]` counts. Render test shows 3 stalled, 2 undecided, then zero stalled after holds.

Information density: cognitive load pass (no duplicated Approved rows or new actions); priority pass (Stalled between Ready and Not ready yet, count beside Builds); scanning pass (aligned links, smaller reasons, no clipped stalled text); progressive disclosure pass (title opens the existing reader). At 658 coordinator actions wrap onto two lines without obscuring the count. No changes recommended.

## Standards

Reviewed `git diff 43c2a1b...HEAD` against local AGENTS, workspace rules and standards baseline. No findings. The initial host-boundary test caught host details in the platform runner; moved request construction and error interpretation to core forge, leaving process execution in platform. Boundary tests now pass. Declined: none.

## Spec

No findings against the brief and ticket for checkout-local work. Both fixture roots and five dependants, all four recovery cases, status, list and spec decision verified. Declined: the external Stop hook and coordinator wake policy are explicitly outside scope.

## Risk

No blocking findings. Safety fact (level 4, run against the binary): unavailable optional services still give usable JSON and the CLI does not delete expired hold evidence. `tests::december_chain_and_lone_ticket ... ok`, `tests::step_precedes_hold_and_review_and_expired_holds_are_not_deleted ... ok`. Window fields are additive with serde defaults. The existing `coordinator_controls` test twice hit `ExecutableFileBusy` launching its copied test binary (`input_tests/wake.rs:95`); passed alone, in the serial gate and in the final default gate without edits to that harness. Declined: real GitHub and the owner's running window, by instruction. No standards/spec/risk blockers.

## Verification and commits

`docket check` valid, existing stale Go warning on closed `docket-b1n` left untouched. `git diff 43c2a1b...HEAD --check` clean. `RUST_TEST_THREADS=1 scripts/gate.sh` and final plain `scripts/gate.sh` both exited 0. Final log `/tmp/dnc42-final-gate.log`: 420 passing Rust test executions including the boundary rerun, 0 failed. Tail excerpts:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (417 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.280s

OK
```

- `939208b` ticket first
- `b484982` shared forge query and bounded transport
- `dceb8cf` pure accounting, snapshot evidence and core tests
- `908e758` CLI, help, skill and fixtures
- `119b8bc` Go tab, status, wire and rendered test
- `1874ea8` decision 39 and README
