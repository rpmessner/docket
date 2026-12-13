# docket-dnc.4 — review round 1 fix

Commit `aa3ef88` on `feat/docket-dnc.4-documents-check`. Hook passed (`tickets valid`); clean worktree.

Fixed the Important finding: `doc path` prints the bare path and one newline on a terminal or pipe unless `--json` is explicit. This deliberate exception to decision 10 preserves `$(… doc path …)` callers. It supersedes the first report's piped-output note. Other commands retain automatic piped JSON.

- Reproduced the mismatch against Foreman. New piped-byte regression failed before the fix and passed after. A pseudo-terminal also printed the bare path to this report.
- `DOCKET_CHECK_PARITY=1 mise exec -- cargo test --locked --release --test check_parity -- --nocapture --test-threads=1`: passed. All 16 kinds in main and linked checkouts matched Foreman for both bare bytes and explicit JSON (64 comparisons). All eight registered checks matched. Largest: ui-o-matic, 419 tickets, 31 runs, median 6.796 ms, p95 7.825 ms, max 8.139 ms.
- `scripts/gate.sh`: exit 0, Rust tests and doc tests passed; advisories, bans, licenses, sources OK; lint floor OK (68 entries, 3 crates); text guard OK (17 tests, 0 expectations); 9 Python tests OK. `git diff --check` passed.

No open round 1 findings.
