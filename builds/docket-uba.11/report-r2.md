Review fixes committed as `ddce99ed`, on top of `4aa9aaa9`. Branch is clean and unpushed.

- A `records_only` verdict cannot approve an ordinary work ask or close its ticket. Records asks reject files belonging to tickets in another open PR's branch or `Tickets:` line, including the run's own ticket. The regression test makes a real clean Git merge and shows the visual approval would go stale; the same merge carries approval in the nonvisual control.
- A nonempty `after_merge` must account for each known required command. Missing commands return `not_allowed` and leave the run open. Foreman can retry under a new frame ID with an exact list (surrounding whitespace ignored, order irrelevant). Omitted or empty lists still hand off in Review. The test refuses `true` for `task install`, then accepts the corrected command.
- Tests cover a fresh pass overriding a committed failure only at the exact live head, the answers and card columns, and both approval and refusal across a 101-file PR. The wire schema is unchanged.

**Verified:** all 1,416 core, CLI (no window), and wire tests passed, including all 37 connect tests. Workspace Clippy (`-D warnings`), formatting, and `docket check --all` passed. Try `cargo test -p docket-cli --no-default-features --locked --test connect`.

The separate `verify-merge` fixture mismatch on retired v2 receipts remains as reported in round one; it reproduced on the untouched base. No live Foreman or GitHub merge was run.
