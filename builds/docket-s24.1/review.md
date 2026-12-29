# Review: docket-s24.1

Coordinator t805, 2026-12-25. `report.md`, head `2b6c8a5e`. Accepted.

- One `github_refused` line per refusal in the existing `events.jsonl`: GitHub's message, `retry_after`, a `rate_limit` snapshot (GraphQL and core) and the refused bucket's own headers from a one-point `gh api graphql -i` query (the coordinator's 18:36 UTC evidence showed the two can differ).
- Checked the parser against real `gh api graphql -i` output captured by the coordinator: headers end with `\r\n\r\n` (handled), header names are matched case-insensitively, the error body carries `type` and `code`. A planted `Authorization` header is dropped (tested).
- Reads happen once per backoff window in the window and once per process in the CLI; backoff timings unchanged.
- Accepted gaps: no older-binary test for the new `Detail` variant (an `Unknown` fallback exists); the CLI path shares the tested parts but has no test of its own.
- Siblings s24.2 and s24.3 touch `pulls/forge.rs` and `pulls.rs` nearby; resolve at merge.
- Gates: gate.sh ok at 2b6c8a5e. Publish reruns it.
