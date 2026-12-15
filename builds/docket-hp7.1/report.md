# docket-hp7.1 — coordinator board

`docket stalled --json` now returns the board in one invocation. The CLI reuses the observed holds, questions, steps, terminal snapshot, pickup rules and pull listing. It requests terminal history only for candidate reports. No skills, config or ticket files changed on this branch. Contract: `docs/specs/docket.md` decision 39.

| go-state key | Python | Docket before | Agreement |
|---|---|---|---|
| stale_holds | Duplicate ask or owner beside accounted review immediately; after >1h any non-wait (including missing dependency or PR URL). | observed_holds retains inconclusive targets; stalled ages only rescope. Holds precede reviews. other_open_asks supplies duplicates. | Different in principle. |
| finished_epics | Nonclosed epic with children all directly closed. | finished_epic requires no open descendants; returns direct count. | Different under a prematurely closed child. |
| go_outside_queue | Direct open/deferred Go non-epic outside ready --go minus running and open blocked_by; include stalled root/why. | Go source, eligibility, capacity and account; no combined list. | Same ingredients. |
| needs_design | ready --go needs_design except pending. | dispatch + design_wait. | Yes. |
| needs_attention | Accounted turn_ended/build_blocked/build_error unless PR read skipped. | Accounted plus CLI skipped notes. | Yes. |
| skipped | Stopped rows with named/global PR failure reason. | CLI global string, no row list. | Same evidence, different shape. |
| unreported | In-progress non-epic without open ask/step, live wait or manual check; canonical loop and current report, stopped/finished terminal, no open PR on branch. | No combined rule; live labels and open pull mentions alone insufficient. | New; Python can fail on unavailable Herdr. |
| board | work if finished, actionable design, stopped (including skipped), unclaimed Go or ready open outside queue; else empty. | Ready and pickup rules, no scalar. | New aggregation. |

Main checkout baseline (235 tickets): Python returned empty, no stale holds or finished epics. No stalled roots, no rescope holds in store, no epic satisfying even the weaker direct-child condition. Differing IDs: none. Use core rules. Coordinator authorized unmodified script only for comparison/timing.

Before (seconds, main checkout): go-state.py 2.572/2.618/2.622 median 2.618 exit 4; installed stalled --json 0.750/0.722/0.922 median 0.750 exit 0.

After (same main checkout, Python perf_counter equivalent `time.monotonic`, subprocess stdout captured, three wall times each): unchanged `python3 ~/.agents/skills/dispatch/scripts/go-state.py` 1.574/1.453/1.521 median 1.521 exit 4; `../docket-boardcall/target/release/docket stalled --json` 0.497/0.451/0.495 median 0.495 exit 0 (~3.1× faster paired). CLI release built `--no-default-features --locked`; not installed. Network and desktop load vary; an earlier unoptimized debug median was 2.839 vs Python 2.771. All three final samples for both commands said empty, all lists empty (Python omits empty design/skip lists). No real discrepancies.

## Standards

Reviewed `git diff e8a700d4fa678c1c11b7b86f750b441e4fdb7342...HEAD`. Fast-forwarded to coordinator-requested 7f8413e (#222); Graph and its documents are upstream, not judged here. Board commits d922dee and f0cec01. Projection, no lifecycle or stored state. Shared pickup, hold expiry, duplicate ask and document-name rules. No open findings.

## Spec

Two important findings fixed and retested in f0cec01: (1) offline board initially offered in-progress claims when ready --go did not; both now share `Facts::available_offline`. (2) Python's owner hold beside PR alert never fired because the owner step precedes review. Per t1fx, use the open pull and known absence of a build terminal directly. Unknown Herdr or a build terminal does not trigger the alert. `accounted` remains unchanged. Both regression tests failed before the fixes, then passed. No outstanding findings.

## Risk

The compatibility fact was checked against the installed binary on the main checkout: parsed `tickets` and `skipped` equal, PTY `script -qec` output identical (`0 stalled`). Piped output defaults to JSON, so comparing piped bytes would include new fields. Existing contract tests also cover nonempty rows and expired hold bytes unchanged. Herdr/forge reads are observations, not atomic; unavailable history or incomplete branch evidence for a stopped candidate returns unknown, never a guessed report. Symlink reports rejected. No persistence changes or open critical/important findings.

## Verification and handoff

13/13 focused CLI stalled tests passed, including direct vs descendant completion, stale age and duplicate, hidden approvals, design, attention/skip, current round and branch matching, parked and absent Herdr. `git diff --check` clean, worktree clean. Main `docket check` valid, no errors; claimed/nothing running warnings for docket-4bo.13, docket-hp7.2 and docket-hp7.3. No test terminals or windows started. No remaining build work. Publication and ticket close belong to coordinator; consumer switch belongs to skills.

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exit 0; log `target/hp7-gate.log` (ignored). No failed tests. Two fixture CLI warnings for missing evidence/recommendation, not compiler warnings. Final checks:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (816 tests, 0 expectations)
Ran 10 tests in 0.244s
OK
```

## Skills mapping

Preserve script exit policy in the consumer (stalled itself exits 0 on successful reads). Check `$.unreported_reason` when `$.unreported` is null. Lists are always emitted; `$.skipped` remains legacy notes, not stopped rows.

| go-state key | stalled --json path |
|---|---|
| go_outside_queue | `$.go_outside_queue` |
| board | `$.board` |
| needs_design | `$.needs_design` |
| needs_attention | `$.needs_attention` |
| skipped | `$.skipped_builds` |
| unreported | `$.unreported` (null → `$.unreported_reason`) |
| stale_holds | `$.stale_holds` |
| finished_epics | `$.finished_epics` |
