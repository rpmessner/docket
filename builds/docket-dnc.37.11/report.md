# docket-dnc.37.11 — Graph batch Go and Undo

Ready on `fix/docket-dnc.37.11-log-batch-go`, commit `39d251d8311f6b2e4bf4a80b0e27158438a76b21` against `66cdfd0c992630d0e21d92049ce82e206b360b7c`. Clean worktree. No push, PR, or ticket edits.

Example journal lines (fixture IDs, illustrative timestamps):

```jsonl
{"time":106,"pid":42,"source":"window","repo":"demo","epic":"test-1","kind":"batch_go","scope":"all","count":2,"ids":["test-1.1","test-2.1"]}
{"time":107,"pid":42,"source":"window","repo":"demo","epic":"test-1","kind":"batch_undo","count":2,"ids":["test-1.1","test-2.1"]}
{"time":108,"pid":42,"source":"window","repo":"demo","epic":"test-1","kind":"batch_go","scope":"epic","count":0,"ids":[],"reason":"Another write has locked this repo"}
```

`epic` is the target for `scope: epic` and only the visible graph for `all`. Both actions log the IDs from the successful write receipt. Failures carry zero changes and a sanitized reason; the UI still shows the original error. `docket ui events --summary` prints one action per outcome alongside single Go, e.g. `Go (all epics): marked 2` and `Undo Go: cleared 2`. Pointer hits are not counted twice.

## Standards

Ready. Existing FSM and controls unchanged; logging runs after persistence, before Undo discards the receipt. No shared pane or protected files changed. Hook passed.

## Spec

Ready. `input_tests::wake::graph_batch` initially returned `[]` for the expected batch records. Now verifies hover silence, keyboard failure, both scopes, epic ID, IDs/counts, failed Undo and successful retry through the rendered controls and journal. `graph::batch::tests::journal_reason_excludes_arbitrary_repository_text` verifies diagnostic redaction. No scratch windows opened; only existing docket PID 180748 had the normal runtime directory.

## Risk

Mixed log compatibility proven by the CLI socket test (level 4): `test tests::summary_prints_actions_once_and_reads_older_log_records ... ok`. It exercises old entries, single Go, click, batch Go, Undo and failure together. Older binaries predate these enum tags and cannot summarize new entries (`crates/docket-cli/src/ui/summary.rs`, typed Record parsing); use the matching CLI. Raw event streaming is unchanged. No forward compatibility requirement. No other items deferred.

Review: Standards 0, Spec 0, Risk 1 minor mixed-version limitation. Ready.

## Verification

`docket check` valid; `git diff --check` clean. `scripts/gate.sh` exit 0, 113 window tests passed, no failures. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
...
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

text guard ok (233 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.267s

OK
```
