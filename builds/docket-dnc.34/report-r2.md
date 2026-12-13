# docket-dnc.34 — Round 2 integration

Merge `53c5a5dd37279c90679bc55bf30002f68389e446` combines `afcc9db` with `origin/main` at `342de28`. Clean worktree. No protected-file diff against main. No push or PR.

Kept one-click ticketless approval and the store's failure reason. The chooser and partial-ticket receipts are gone. Remote lookup is independent of the checkout error. On Pull requests, the normal heading link remains when the current reload resolves a supported remote. No link, stale listing or secondary remote error replaces the outage message when discovery fails. Other screens show the message alone.

## Checks

- `scripts/gate.sh` exited 0. All 105 window tests passed, including ticketless approval, failure/retry and a new GPUI test for unreadable tickets with and without a remote. `host_protocol_stays_in_forge`, `docket check`, the commit hook and `git diff --check origin/main...HEAD` passed.
- Workspace 15 silent, isolated runtime and stub data, PID 3616251. Flipped `core.bare`, moved the folder and denied ticket read access separately. Each removed pull #7. Restoring each brought #7 back in the same window. Bare and denied kept the forge link; the moved repo showed only the missing-folder message. Closed the scratch window. The remaining docket PID 3582404 used `/run/user/1000`, not the scratch runtime.
- Refreshed [bare](evidence/after-bare.png), [moved](evidence/after-moved.png), [ticket permission](evidence/after-tickets.png), [recovery](evidence/after-recovery.png) and [failed Approve](evidence/after-approve.png); added [Board during the outage](evidence/after-board.png). Approve used the GPUI shot renderer after a pointer click racing reload. No external link was launched.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (222 tests, 0 expectations)
Ran 10 tests in 0.251s
OK
```
