# docket-lqi.9 — local note dates (partial: Mac execution pending)

Commit `7b306c20f998d89520416f1062d1fc1c457ca0b1` on `feat/docket-lqi.9-local-dates`. The integration merge reported already up to date at `ea9ef12`. The coordinator supplied the missing blocker fixture after the commit hook rejected the first attempt. Neither untracked ticket was staged.

`crates/docket-cli/tests/write.rs` runs `docket note` in a disposable Git repo with child-only TZ settings for Honolulu (UTC-10) then Kiritimati (UTC+14). It checks each saved Markdown date against `/bin/date +%F` immediately before and after the write to tolerate midnight, and requires different dates. `docs/specs/macos.md` M8 records the existing Jiff features. No production changes: `Ticket::add_note` uses `status::today()` with `TimeZone::system()`.

## Evidence and review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: fixed formatting. `git diff --check` clean. No new platform selection, dependency, lint exception or workflow edit. No open findings.
- Spec: the UTC-only fixture first failed for Kiritimati with both dates 2026-12-14. Giving each child its intended zone passed on Linux. [Hosted macOS run 49412249686](https://github.com/rpmessner/docket/actions/runs/49412249686) passed both builds, ticket reads and workspace test compilation in 4m33s. **It did not execute the test.** The coordinator is awaiting approval for the test job. Merge the integration tip when available and request another hosted run before closing. Journal checks are a separate slice. No screen needed; no Mac contact, windows, captures, browser or scratch terminals.
- Risk: only the test helper changes; existing callers still get UTC. `cargo test --locked -p docket-cli --no-default-features --test write` returned `22 passed; 0 failed`, including both note tests. No production persistence, API, wire, global environment or shared configuration changes. No open code findings.

## Linux gate

`docket check` in main returned valid (unrelated docket-av0 claim warning). `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Tests emitted missing evidence and recommendation warnings. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (529 tests, 0 expectations)
Ran 10 tests in 0.351s
OK
```

## Try it

Owner only: from the docket checkout at this commit on `work_mac`, run `cargo test --locked -p docket-cli --no-default-features --test write tests::note_dates_match_local_date -- --exact`. Expect `test tests::note_dates_match_local_date ... ok` and `1 passed; 0 failed`. No window opens or real ticket changes.
