# docket-hp7.4 — guard facts

Clean build branch `feat/docket-hp7.4-guard-facts`, HEAD `429c407b7d04fd94747b61d806f8b57be7dc7b1c`. Local commits: `0089410` checkout query, `5dcb186` null/key tests, `6413d0f` guard inventory and contract, `bed0975` requested integration merge of `7f8413e`, `429c407` alias compatibility test. No push, PR, hook or skill edits, or scratch terminals.

Per t1fx, checkout lookup is separate: adding a sixth field to `pull show` would make the installed hook deny every merge. `docs/guard-facts.md` covers the two JSON-only commands. Neither new query writes records, contacts GitHub or approves anything. The savings from changing the external callers are deferred; this does not make merge approval a single call.

## Standards

Reviewed from `e8a700d4fa678c1c11b7b86f750b441e4fdb7342`, separating the Graph changes from the requested integration merge. Fixed a zero-sized map lint and a redundant qualification. The first gate caught the moved deprecated alias in `tests/commands.py`; moved its single exact exception to the shared declaration and checked the returned alias against the parser fixture. No open findings.

## Spec

Both new binary tests failed first on unknown commands. The passing contracts cover two origins with the same repo name, a fork, ambiguity, watch-only, no match, a noncanonical URL, explicit nulls, and the exact five approval keys including a null head. The empty-store test pins paths, flags, commands and UI actions. The inventory includes `kept` and the legacy locations. Adding a name to a store group or an owner flag to a catalog command changes the pinned contract. No open findings against the revised scope.

## Risk

Store readers and writers use the same names as before. Checkout lookup uses the receipt resolver, returns no watch-only path, and never invokes the live approval/hold cleanup path. The installed guards still require the exact head. External verify-merge: two harness tests passed; 12 receipt cases, 0 mismatches; Python, shell and Pi switched; 441 file sets, 137 command checks, 0 discrepancies. Simulated racing push rejected. No open findings. External hook adoption and unrelated Graph behavior were outside this build.

## Final verification

`docket check` in the main checkout: valid, no errors; unrelated claimed-ticket warnings. `git diff --check 7f8413e...HEAD` clean. `nice -n 19 env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 scripts/gate.sh` exited 0. Log: `/tmp/docket-hp7.4-gate-final.log`. Rust test summaries including the repeated boundary check: 806 passed, 0 failed, 0 ignored. Missing evidence/recommendation warnings came from a scratch question fixture.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (814 tests, 0 expectations)
Ran 10 tests in 0.253s
OK
```

## Remaining work for guard owners

- `merge-approval.py`: replace its checkout scan with `docket pull checkout URL --json`. Require `reason=tracked` and an absolute `checkout`. Keep `pull show URL --json` and all existing approval, URL and head checks.
- Owner shell and file-write guards: read `docket guard paths --json` for `git_common`, `checkout`, `data_root`, `data` and `config` instead of hard-coded record paths. For command checks use `owner_flags`, `owner_commands` and `owner_ui_send`; preserve scratch isolation, link checks and existing refusal policy.