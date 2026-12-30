## Summary

Tickets: docket-583

Foreman can now refuse a line docket sent it, instead of leaving docket to repeat it forever. The spec's run table now has the offered → finished step that `connect.rs` already allowed.

```diff
 FromForeman
+  refusal { id?: string|null, line?: uint32|null, reason: unparseable | schema | unsupported_version }
+    line = 1-based count of every newline-ended line docket wrote on this connection
+    not acknowledged; carries no id of its own
 hello
-  version 1
+  version 2 (foreman sends refusal only to a docket that says 2 or more)
```

| Refused line | What docket does |
| --- | --- |
| offer, still offered | fails the run and frees its slot |
| repeated start of a run already claimed | drops that line; the working run keeps its slot |
| answer | run stays waiting with the reason shown; delivered again once per new connection until acknowledged |
| Stop | stays stopping with the reason shown; not sent again; slot held until foreman finishes |
| hello (unsupported version) | ends only that connection; open runs are kept |

Every run refusal shows in `docket show <ticket> --json`. `docs/specs/foreman.md` describes the refusal message, how lines are numbered and each case above. Foreman's coordinator reviewed this contract before it was built.

## Try it

In the worktree, run `cargo test -p docket-cli --no-default-features --locked --test connect`. Scratch CLI fixtures refuse an offer, an answer, a Stop and a hello, then reconnect, and check redelivery and slots without touching the live queue.

## Evidence

- **Before:** a declined offer came back in the next hello, and refusals of answers and hellos were rejected as unknown messages.
- **After:** 65 unit and 17 connection tests pass, and so do the slot suites: 124 CLI tests, 60 core tests, `verify-slots`. Workspace Clippy with `-D warnings`, fmt and `docket check` pass.
- `connect --schema` matches the pinned fixture byte for byte. A structural comparison with v1 shows only the changes above.
- **Not verified:** a live run with foreman. Foreman adds refusals in a later slice, against this schema commit.
- The repo's full checks run once, just before the merge, on the final code merged with main.

## Merge Danger

**Door:** two-way

**Blast Radius:** foreman connection

Docket's `hello` now requires protocol version 2, so a foreman built against version 1 must update. No foreman connects yet; its connection slice is still being built.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
