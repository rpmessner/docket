## Summary

Tickets: docket-xsr

Adds `docket connect`: a lasting line-protocol connection that foreman uses to run docket builds. Docket offers starts from its existing slot ranking, relays your questions, answers and picture picks, reports approval at the exact PR commit through the existing pinned approval reader, and handles Stop through the existing instruction hold. A run holds its slot until foreman finishes it.

```mermaid
sequenceDiagram
    participant Foreman
    participant Docket
    Foreman->>Docket: hello
    Docket-->>Foreman: offer (ticket, checkout, pinned base)
    Foreman->>Docket: progress (first one claims: Go, blockers, holds, parking rechecked)
    Foreman->>Docket: ask (question, picture pick, merge)
    Docket-->>Foreman: answer (text, pick, approved at head, merged, unanswered)
    Docket-->>Foreman: stop (owner Stop)
    Foreman->>Docket: finish (merged, stopped, failed) -> slot released
```

- Runs follow a `docket-fsm` table (`connect/run.rs`). Repeated messages are deduplicated through stored receipts, so a restart replays offers, answers and stops without starting a ticket twice.
- Foreman can decline an offer it hasn't claimed with `finish stopped` or `finish failed`.
- `finish merged` re-checks that the PR merged at the approved commit. A `merged` answer means it already merged there; it's not permission to merge again.
- When docket can't offer a grant (a checkout that can't be pinned, or a resume that belongs to the old route), it sends a diagnostic without closing the connection.
- `docket show <ticket> --json` includes the open run's stage and whether foreman is connected. The window doesn't change.
- The wire types are declared in Rust. `connect --schema` generates the JSON schema, pinned at `crates/docket-cli/tests/fixtures/connect.schema.json`, and a test keeps the two byte-identical. Foreman pinned the schema at `b110e661`, which is unchanged at this head.

## Try it

In the worktree, run `cargo test -p docket-cli --no-default-features --locked --test connect`. The fixtures run the real CLI as a child process and cover:
- restart replay in the offered, working and waiting states;
- picture picks;
- approval at the exact commit;
- Stop, declining an offer, Go withdrawn before the claim;
- answers for already-merged PRs and questions answered without text or a pick;
- slot release.

## Evidence

- **Connection tests:** 13 pass.
- **Other suites:** the 63 receipt tests, the question, slot and help suites, `verify-slots` and `verify-collisions` pass.
- **Merge-guard comparison:** 0 discrepancies across the Python, shell and Pi guards (441 file sets, 137 command checks).
- **Lint:** workspace Clippy with `-D warnings` and fmt pass.
- **Coordinator review, round 1:** found an offer that could hold a slot forever; Go not rechecked at the claim; failed offers going unexplained; and merge asks that could wait forever. All four are fixed, each with a test.
- **Not verified:** a paired run with the real foreman and a real GitHub Approve and merge. That waits for foreman's slices, which start after this merges.
- The repo's full checks run once, just before the merge, on the final code merged with main.

## Merge Danger

**Door:** two-way

Additive: a new command and a new ledger file. Nothing uses it until foreman connects.

**Blast Radius:** slots

A connected foreman's runs count against the machine's build limit. Automatic starts need a configured machine-wide limit. An unreadable connection ledger fails slot reads closed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
