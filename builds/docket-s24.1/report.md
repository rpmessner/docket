# docket-s24.1 report

## What changed
When GitHub refuses a read for rate limiting, one `github_refused` line is appended to the existing interaction log, `events.jsonl` in `docket_platform::journal_dir()` (the window's log, rotated at 4 MiB). `docket events` and the CLI summary read it.

Example line (pretty-printed here; the file holds one JSON object per line):

```
{"machine":"Local","time":1766680000000,"pid":4242,"source":"pulls","repo":"demo/alpha","epic":null,
 "kind":"github_refused",
 "message":"API rate limit already exceeded for user ID 42.",
 "retry_after":30,
 "rate_limit":"graphql used=5000 remaining=0 reset=1766680600; core used=12 remaining=4988 reset=77",
 "refused":"resource=graphql used=5000 remaining=0 reset=1766680600 type=RATE_LIMIT code=graphql_rate_limit"}
```
`retry_after`, `rate_limit` and `refused` are omitted when unknown. Only these fields are kept, so the line holds no token.

- `docket-core::forge::refusal` (new): parses GitHub's own line and `Retry-After` from stderr, and reads the quota. Two reads: `gh api rate_limit` (GraphQL and core: used, remaining, reset) and `refused_bucket`, a tiny `gh api graphql -i` query that keeps only the `X-Ratelimit-*` headers and error `type`/`code`. The second one is the coordinator's late request: `rate_limit` can describe a different bucket than the one that refused.
- `docket-wire`: `Detail::GithubRefused`, and `journal::{append, record}`, which the window's `Journal` now shares (same lock, same rotation) so the CLI can write too.
- Window: `throttle::observe` uses the shared parser, reads once per backoff window (after the generation check, so late readers never read) and logs. Backoff timings are unchanged.
- CLI: `read_live` logs the first refusal per process, with the same reads.

## Evidence
- Final gate, from the main checkout: `closeout.py gate docket-s24.1 ... scripts/gate.sh` returned `gates feat/docket-s24.1-refusal-log: ok` at HEAD 2b6c8a5e. Command: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. An earlier gate failed on `journal_failures_do_not_stop_ticket_selection` (my refactor moved the simulated-full-disk check before file creation); fixed and rerun.
- New tests: `pulls::tests::a_primary_refusal_logs_githubs_message_and_both_quotas` (test double `gh`: "API rate limit already exceeded", both buckets, refused headers; a second attempt in the open window writes no second line), `pulls::tests::a_secondary_refusal_logs_retry_after_even_when_the_quota_is_unreadable`, `forge::refusal::tests::{keeps_githubs_words_and_retry_after, refused_bucket_keeps_only_quota_headers_and_the_error_kind, snapshot_reads_both_buckets}`. The refused-bucket test asserts a planted `Authorization` header is not kept.
- Throttle tests stay green. Three existing tests count `gh` calls; they now expect the extra `api` calls (one `rate_limit`, one `graphql -i`) and one was renamed to `secondary_limit_pauses_other_checkouts_and_reads_the_quota_only_for_the_log`. Delays still come from `Retry-After` for secondary limits.
- Not run end to end against real GitHub; the CLI path has no test of its own (it shares the tested parser, readers and writer).

## Review notes
- Standards: workspace clippy is clean. Disallowed `.ok()` and `serde_json::Value` were replaced. One small refactor beyond the ticket: the window `Journal::append` now delegates to `docket_wire::journal::append`.
- Spec: one log line per refusal with the message, `retry-after`, and a GraphQL and core snapshot. Reads are per refusal, at most once per backoff window in the window. In the CLI it is once per process, since the CLI has no backoff window.
- Risk, wire format: `Detail` gained a variant. An older reader of `events.jsonl` sees an unknown `kind`; `Detail::Unknown` exists, but I did not test an older binary. The log file format is otherwise unchanged.
- Risk, cost: during a refusal the window makes two extra calls (one REST, one GraphQL). The GraphQL one is refused too when the points are spent, so it costs about nothing then.
- Open: `refused_bucket` is a second request, not the refused response's own headers. gh does not expose those on a refused `pr list`, so this reads the same bucket right after.
- Unverified: the exact output shape of `gh api graphql -i` on a refusal, from the coordinator's description only.

## Gates
`cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-s24.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed at 2b6c8a5e.

No `Try it`: nothing a user sees changes. No test sessions started; gate terminals t830, t83h, t83j, t846 are finished or killed.
