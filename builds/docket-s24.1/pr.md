## Summary

When GitHub refuses docket a read for rate limiting, docket now writes one line saying why to its existing log (`events.jsonl`, read by `docket events`): GitHub's own message, any retry-after time, a snapshot of the GraphQL and core limits, and the refusing bucket's own headers.

```diff
 a gh read is refused for rate limiting
   back off as before
+  once per backoff window (once per process in the CLI):
+    gh api rate_limit                  -> GraphQL and core used, remaining, reset
+    gh api graphql -i '{viewer{login}}' -> the refusing bucket's X-Ratelimit-* headers, error type and code
+    append {kind: github_refused, message, retry_after, rate_limit, refused} to events.jsonl
```

Why both reads: on 2026-12-25 a refused call's own headers said 5,000 of 5,000 used with a reset at 18:41 UTC, while `gh api rate_limit` at the same moment said about 1,400 used with a reset at 19:05 UTC. The next refusal can now be matched to the bucket and the time.

The line keeps only these fields, so it holds no token. Backoff timings are unchanged.

Tickets: docket-s24.1

## Evidence

Example line:

```json
{"source":"pulls","repo":"demo/alpha","kind":"github_refused","message":"API rate limit already exceeded for user ID 42.","retry_after":30,"rate_limit":"graphql used=5000 remaining=0 reset=1766680600; core used=12 remaining=4988 reset=77","refused":"resource=graphql used=5000 remaining=0 reset=1766680600 type=RATE_LIMIT code=graphql_rate_limit"}
```

Tests:
- `pulls::tests::a_primary_refusal_logs_githubs_message_and_both_quotas`: a fake `gh` refuses; one line with both quotas; a second refusal in the same backoff window writes none.
- `pulls::tests::a_secondary_refusal_logs_retry_after_even_when_the_quota_is_unreadable`
- `forge::refusal::tests::{keeps_githubs_words_and_retry_after, refused_bucket_keeps_only_quota_headers_and_the_error_kind, snapshot_reads_both_buckets}`; the bucket test plants an `Authorization` header and checks it is dropped.
- The parser's input matches real `gh api graphql -i` output, checked by the coordinator (headers end with a blank CRLF line, case-insensitive names).

Not run against a live refusal. The CLI path shares the tested parser and writer but has no test of its own.

Nothing to try: nothing on screen changes. After the next refusal, `docket events` shows the line.

## Merge Danger

**Door:** two-way

**Blast Radius:** event-log

The log gains a new kind; an older docket reading `events.jsonl` falls back to an unknown kind. During a refusal the window makes two extra calls, once per backoff window.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
