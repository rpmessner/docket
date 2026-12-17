# docket-8i6.3 — Pending window notices

Branch `feat/docket-8i6.3-pending-notices`, base `ce55984ce362691a0f1a5d536718399997d6301d`. Clean worktree. No push, PR, ticket changes, children or scratch terminals. Integration advanced four commits during the build; verification is against the assigned base.

- `0ff0cc4c41f6e61e6c80df4dc072ba724e0b4e23` stores typed window wake receipts in the Git common directory's `docket/notices.json`. The existing coordinator warning shows waiting work. Replay rechecks the subject and resolves the current destination; it stores neither terminal addresses nor paste text. Includes decision, triage, removed-Go, proposal and pull wake handling in addition to ready batches. The existing merger exception remains.
- `4218fa8b8297d34b4de8a432295ec45cccd670c5` keeps a confirmed ready receipt across a subsequent offline restart and prevents an unrelated success clearing an uncertain receipt.

## Evidence

Before: `offline_restart` recorded zero sends if the coordinator came up before the window reopened. `offline_decisions` had no waiting receipt. Extending the restart test to reopen offline again after delivery initially produced two pastes to t41.

After: fake Herdr records exactly one ready paste to t41 across both restarts. `offline_claim` restores a waiting warning offline, then finds the receipt “ticket already claimed” and no paste. `offline_decisions` splits two pending decisions between t41 and t99. `backlog::unreachable` checks the proposal receipt changes to notified. `uncertain_is_not_retried_at_repo` covers a fallback, restart and another coordinator change. `only_one_reader_can_reserve_a_paste` verifies a second stale reader cannot claim a reserved or ambiguous notice. All passed in the final gate.

## Review notes

- Standards: fixed Clippy findings and used the receipt machine for deferred reservations and outcomes. Backlog delivery from Unreachable is declared in the backlog table. No lint exceptions, new dependencies, CLI flags or wire changes.
- Spec: fixed the startup baseline swallowing pending work, a redirect replacing the original status before checking a new claim, and repeat delivery after an offline restart. The ready path checks the approval timestamp, current eligibility and live build snapshot at send time. Stale reasons are retained in the record, not a new layout.
- Risk: writes use a directory lock and atomic replacement. The reservation is persisted before paste. A crash between reservation and confirmation is treated as uncertain, not proof that another copy is safe. This favors avoiding duplicate actionable work; no live process-kill or power-loss trial. Existing live coordinator redirects still pass. No manual desktop, real Herdr paste or forge trial. Coverage is the local window `Wake` path; separate answer, step, pull publication and far-machine protocols were not changed. No remaining fixes identified for the requested fake-Herdr checks.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Workspace: 1,021 Rust tests passed, 0 failed, 0 ignored, including 616 window tests. The remote fixture printed missing evidence/recommendation warnings. Log: `/tmp/docket-pending-final.log`. `git diff --check` against the base was clean. Main-checkout `docket check` returned valid, no errors, idle-claim warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1030 tests, 0 expectations)
Ran 10 tests in 0.353s
OK
Ran 20 tests in 0.007s
OK
```
