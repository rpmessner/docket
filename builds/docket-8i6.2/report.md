# docket-8i6.2 — initiative notice routing

Built on `feat/docket-8i6.2-initiative-routing` in `docket-routing`, from `cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0`. Clean worktree. No push, PR, ticket changes, child sessions or scratch terminals. Integration advanced during the build; this is verified against the assigned base, not a rebase.

- `0b95b83571a721f3d37399f3517c45dd78aa9c7b` resolves ticket notices through live scopes and the existing repo/global fallback. A verified hold or a matching loop and live build keeps the original owner. Step outcomes and remote answer/fix routing use the resolver. Remote changes are resolver call sites only.
- `596815a3fe469d4fecfe52099ca24555ac2fe52c` splits ready receipts and decision pastes by destination, keeps direct answers, and routes pull notices. The receipt machine refuses redirects while sending, uncertain or retired.
- `cc2ca41c12dc408bed9bcbac66302aa23d75d8e0` checks scope again at merge, deduplicates approval pastes by canonical URL and head without gating publication, and prevents an unverified hold from hiding a valid launcher.

As agreed with t1fx, in scoped repos the actionable Approved recipient counts as merger. The initiative copy is informational. If the initiative is gone at merge, the repo retires the build without a self-paste. Unscoped repos retain holder suppression and the existing `approved_merge` paste. Report reminders are external: tested `stalled --scope` selection in docket; sk-e21 and dot-zng own the scripts.

## Evidence

Before implementation fake hc recorded t99 for A's ready, mixed decisions, steps, repairs and advisories, and both approval and merge. The late-start test initially recorded only approval. Final gate: all 12 `input_tests::wake::scoped` cases passed, including three-way ready split, move, ended A, stale worktree identity, uncertain paste, asker versus fallback, both merge timing cases and unrelated pulls. CLI `scoped_report_reminder_has_one_owner` passed. Existing `held_merge`, `approved_merge`, watched merge, retry, catch-up and triage cases passed.

`git diff --check cd2a0e83ea0b2d0312e5ce76a422d8fb86b178e0...HEAD` clean. Main checkout `docket check`: valid, no errors, existing idle-claim warnings.

## Review notes

- Standards: fixed Clippy's discarded error and length findings; redirect is an explicit event in `wake/receipt.rs`, not a parallel retry policy. No lint exceptions or changes to record formats.
- Spec: fixed initial catch-up regression (`triage`) and missing delivery when a scoped coordinator starts between approval and merge (`pulls.rs::merged_notice`, `wake.rs::send_wake`). Moved deduplication after publication in `pulls.rs::published`. No open blocking findings.
- Risk: fake-Herdr tests prove that an uncertain ready paste is not sent again to repo, a live asker receives the private answer directly, and the repo merger receives no second actionable notice. The merge identity is the agreed receipt proxy, not independent forge attribution. A gate run hit OS error 26, Text file busy, starting the existing fake hc at `crates/docket-cli/tests/tests/coordinators.rs:34`. The isolated test and full gate both passed on unchanged source. No fix to that unrelated fixture.

No remaining work identified for this ticket. No real terminal pastes, GitHub actions, desktop trial or external reminder scripts tested. Pending delivery across restart belongs to docket-8i6.3. Recheck the remote resolver hunks when integrating with docket-4bo.16.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Workspace Rust tests: 996 passed, 0 failed, 0 ignored (604 window). The remote fixture printed missing evidence/recommendation warnings; no compiler warnings. Full log: `/tmp/docket-routing-gate4.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1005 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
Ran 14 tests in 0.003s
OK
```
