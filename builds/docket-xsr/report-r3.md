# docket-xsr merge round 3

Merged `origin/main` at `e4db49c3` (#644) into `feat/docket-xsr-connect`. Merge commit: `5fc5ae49`. Resolved `crates/docket-cli/src/slots.rs` by keeping main’s passive ticket-state preview and Foreman’s durable slot accounting. A regression test confirms the preview neither re-offers a consumed grant nor writes to slot history.

Workspace Clippy (`--all-targets --locked -- -D warnings`), formatting, `docket check`, all 13 connection tests, ticket-state tests, CLI and core slot suites, `verify-slots`, and `verify-collisions` passed. The pinned schema and `docket connect --schema` output match byte for byte; no schema change in this merge. The worktree is clean. Nothing was pushed.
