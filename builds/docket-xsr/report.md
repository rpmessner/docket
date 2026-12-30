# docket-xsr build report

`feat/docket-xsr-connect` at `f84a18df`. `docket connect` uses the existing slot rank, question store and pinned pull approval reader. Offers, answers and stops survive a disconnect; a run holds its slot until `finish`. `docket show <ticket> --json` includes the open run’s stage and connection status. Stop uses the existing instruction hold; no window control was added.

**Try it:** From the build worktree, run `mise exec -- cargo test -p docket-cli --no-default-features --locked --test connect`. The fixtures run the CLI as a child process and cover restart replay, picture picks, exact-head approval, Stop and slot release. `crates/docket-cli/tests/fixtures/connect.schema.json` remains byte-for-byte the schema pinned at `1dcda984`.

**Checks:** All 8 connection tests passed. The question, receipt, slot and help integration suites, focused Clippy, `docket check`, `verify-slots` and `verify-collisions` passed. After the final all-project queue change, I reran `verify-slots`, the short collision model and the connection tests. The wider Python/Pi/shell merge harness timed out at 300 seconds after its Rust question and receipt tests passed.

**Still to verify:** A paired run with real Foreman and GitHub Approve/Merge. Automatic starts need a configured machine total and a readable Herdr snapshot so Docket can count old builds. A merge ask must name a pull in the tracked project whose build branch names the ticket, for example `feat/demo-1-work`.
