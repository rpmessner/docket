# docket-tsq — approved dependency waits

A stalled Go blocker now appears once rather than once per dependant. The existing Blocked section shows “Waiting on” with open blocker IDs and titles. Resolved foreign edges use the decision from the existing read-only snapshot. Backlog, missing and unapproved blockers still surface the direct dependant. Closed edges no longer block readiness, as before. No changes to holds or pickup.

## For skills

Use `docket stalled --json` → `tickets[].accounted`. For example: `{"kind":"blocked_by","ticket":"docket-dnc.37.3","reason":"waiting on docket-dnc.37.3, which is stalled"}`. Match `kind`, not the prose. `ticket` is the first unfinished direct blocker, not the root. Skip those IDs in `go_outside_queue` by matching the **outer** row ID. If any blocker is parked or unapproved the row instead has `kind: stalled`, `root` and `why`. Existing stopped-terminal kinds and `skipped` handling remain relevant. No new `ready --go` pickup. Skills and hook files untouched.

## Try it

From `/home/rpmessner/dev/utils/docket-blockedgo` run these separately with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported:

```sh
nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test stalled december_chain_and_lone_ticket
nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --lib --locked stalled_go_group
```

The scratch CLI fixture asserts two stalls rather than seven; the headless desktop fixture checks two roots, the exact list, “Waiting on test-1.2 Land the integration branch” at 658 and 1198 widths, then zero stalls after holds. No browser, preview unit, database or recording applies.

## Evidence

Before the fix the CLI returned `stalled` instead of `blocked_by`; core failed the inherited-chain and foreign Backlog cases. A separate red test exposed cross-repo cycles, and the window test failed on missing waiting text before the view change. Focused runs passed 9 CLI, 4 core, 1 window test. Local cycles fail repository validation; cross-repo cycles are reported as stalled. Main `docket check`: valid, no errors; unrelated claimed-without-running warnings. The commit hook also reported existing docket-akf and docket-e7x warnings.

## Review against 86b7fa1461e1aaced386c443807f9809827cf7df

- Standards: fixed disallowed Result::ok and a Clippy assertion warning; no protected changes or suppressions. No open findings.
- Spec: fixed cross-repo cycle accounting and excluded already displayed live approvals from Blocked. Mixed blockers, inherited approval, closed readiness, parked and unresolved dependencies covered. No open findings.
- Risk: no persistence, locking, configuration or wire-schema changes. ForeignBlocker gained a serde-skipped crate-private decision field; out-of-tree Rust struct literals would need migration. No other workspace constructor exists. The workspace builds and tests passed. No open critical or important findings.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full log `/tmp/docket-tsq-gate.kgFLUE`. Rust result lines total 717 passes including the guard's boundary rerun, 0 failed, 0 ignored. A question fixture printed missing evidence/recommendation warnings. Final output highlights:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (721 tests, 0 expectations)
Ran 10 tests in 0.241s
OK
```

## Not verified

No installed desktop, live cross-repo session, skills integration or external Rust consumers tested. No scratch terminals or desktop windows launched. Coordinator owns downstream skills coordination, publication and ticket closure. No remaining build work.

## Commits

`fix/docket-tsq-blocked-go`, clean and unpushed:

- 0735c0358fa1d2c6196c6eed2844ef29b91f169e — core, CLI tests and docs
- 9558325f2b330665a3701ae956d9b9edabe3c5bf — window and headless test
- 5e4bd8b944378f3348106f4896851be4ad8d3c9e — edge error handling and assertions
