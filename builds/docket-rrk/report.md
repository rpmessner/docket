# docket-rrk — warning for unpublished ticket edits

Ready for coordinator close-out on `feat/docket-rrk-ticket-edit-warning`. No push, PR or ticket closure.

- `dfabfe5df66f3e402483e7214535a8647bc2b461` — check, CLI regression, wake routine, decision 47 and README.
- `427ffa02508be2eba7e8b49dbf1b3664ddff04eb` — read past permissions-only commits, with regression coverage.

`docket check` compares main-checkout ticket bytes to that checkout's HEAD, even from linked worktrees. Files modified more than 24 hours ago get one warning if changed or new. Untracked tickets count because they are unpublished records too. Age is elapsed whole hours since mtime. The coordinator checks at every wake and publishes outstanding edits in a small records PR into the integration branch, never on `main`.

## Evidence

The CLI test failed first with `warnings: []`. It now checks JSON and exit status in a scratch Git repo. Old edits (unstaged and staged) and old untracked tickets warn; fresh edits, clean files and linked-only changes do not. `valid` stays true and exit status is 0. A new ticket before the first commit also warns. All 18 document tests passed. Main-checkout `docket check` returned valid with two existing stale Go warnings and one coordinator config deprecation. Both commit hooks passed.

Final timing on this repo's main checkout (115 tickets): **107.88 ms before, 117.29 ms after (+9.41 ms)**. Median of 11 sequential runs after one warm-up per binary, debug CLI without default features, nice 19. Rebuilt base 1904e49 from the archived crate sources for a comparable run after load subsided. The original overloaded baseline was 538.79 ms, not comparable.

## Review against 1904e49e6443b505d673bfee2fac018b889a998f

### Standards

Ready. No findings. The laziness principle kept the implementation on Timeline's Git log and patch reader, with no new dependencies or public API. No history walk when all files are fresh. Protected files untouched; `git diff --check` passed.

### Spec

Ready. Fixed one important false positive: a committed permissions-only change supplied no patch body and made a clean ticket look edited. Reproduced with the CLI and watched the regression test name test-3 incorrectly before the fix. The final test reports only test-1 and test-4. No open findings.

### Risk

Ready. No open findings. The warning only appends to the existing report; no index, ticket or owner record writes. The linked-worktree CLI test proves that the main checkout supplies even a ticket missing from the linked checkout. Git commands discard inherited hook Git variables. As with other history-derived data, unavailable Git history can suppress the advisory; check does not fail because of it. No review items deferred.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 at 427ffa0. Rust test summaries including the repeated boundary check: 451 passed, 0 failed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (448 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
```

## Try it

In the build worktree, run `nice -n 19 cargo test -p docket-cli --no-default-features --locked --test documents check_warns_only`. Expect one passing test. The scratch JSON includes `ticket test-1 has been uncommitted for 25 hours; publish it in a records pull request`. CLI only: no preview, database, browser recording or window.

## Remaining work

Coordinator owns integration, publication and ticket closure. The two supplied untracked ticket files remain untouched. Scratch terminals: t1gj (base), t1gp (first gate stopped by coordinator for load), t1gt (gate before review fix), t1gv (final gate). All exited; none running.
