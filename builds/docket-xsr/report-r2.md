# docket-xsr review round 2

Fixed findings 1–4 on `feat/docket-xsr-connect` at `bae8a014`. Foreman can decline an unclaimed offer with `finish stopped` or `finish failed`. First progress rechecks Go, blockers, holds and project parking. A checkout that cannot be pinned and a resume that belongs to the legacy route now produce a diagnostic without closing the connection.

At an already merged head, Docket returns `merged` only if an exact owner receipt or the run’s earlier approval covers that pin. This lets Foreman finish the run, not merge again. Owner actions that supply neither text nor a pick now return `unanswered` when they need the run to act. The revised schema is pinned at `b110e661` and was sent to the coordinator.

**Verified:** `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; 13 connection tests, 63 receipt tests, the confirmation/review non-answer unit test, and `docket check`. To try the fixes without a live forge, run `mise exec -- cargo test -p docket-cli --no-default-features --locked --test connect` in the worktree.

**Left alone:** The optional connection-status lock probe in finding 5. No portable non-acquiring check was evident. I did not push or run a live Foreman/GitHub merge.
