# docket-lqi.9 — local note dates

Linux gate passed. Hosted macOS execution is pending coordinator dispatch after publication.

`feat/docket-lqi.9-local-dates` at `d9d4f69ea79f800b24796d5e09c502ec67e86c46` merges `origin/feat/docket-dnc.37.3-split-desk` (`648129aa4ec183250c38460087e1628f2d829632`) into `54d27e4`. The merge retained upstream fixture changes without conflicts. Ancestry check passed and tracked files are clean. No push, ticket edits or scratch terminals.

## Standards

No findings. The slice from `7b306c20f998d89520416f1062d1fc1c457ca0b1` against `ea9ef12f677fba1a61ea8a9ca5c19265b242c379` and the diff against the merged integration tip have the same stable patch ID (`993461e71df50a07ea16dc63abf46e0d816489a1`). Only `crates/docket-cli/tests/write.rs` and `docs/specs/macos.md` differ. `git diff --check` passed. No new dependencies, target selection or lint exceptions.

## Spec

No code findings. M8 now documents Jiff’s existing `tz-system` and `tzdb-zoneinfo` features. `Ticket::add_note` already uses `today()` with `TimeZone::system()`. The regression test runs the real CLI in a temporary repository, first in Honolulu (UTC−10), then Kiritimati (UTC+14). It requires distinct saved Markdown dates and compares each to `/bin/date +%F` before and after the write, allowing for midnight. Journal checks and unrelated integration changes are outside this ticket.

## Risk

No findings. The helper sets TZ only on child processes; existing callers still use UTC. No production persistence, shared configuration, API or wire changes. `cargo test --locked -p docket-cli --no-default-features --test write` on Linux exercised both the existing note test and the rollover test: `22 passed; 0 failed`.

## Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Across 43 Rust summaries, 744 passed and 0 failed including the repeated boundary check. Passing suites printed question timeouts, missing evidence/recommendation warnings and offline notification diagnostics. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (748 tests, 0 expectations)
Ran 10 tests in 0.767s
OK
```

`docket check` in main returned valid, no errors, with unrelated inactive claim warnings for docket-4bo.13 and docket-icl.

## Not verified

No Darwin execution this round. The earlier hosted run 49412249686 compiled tests but did not execute this check. The current Mac workflow includes the CLI suite; the coordinator should verify it passes against BSD date on this head. No screen is required for this CLI-only check. No Mac contact, windows, browser or captures.

## Try it

Owner: in the macOS docket checkout at `d9d4f69`, run `cargo test --locked -p docket-cli --no-default-features --test write tests::note_dates_match_local_date -- --exact`. Expect `test tests::note_dates_match_local_date ... ok` and `1 passed; 0 failed`. No window opens or real tickets change.
