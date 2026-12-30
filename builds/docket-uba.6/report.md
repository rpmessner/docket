# docket-uba.6 build report

Commit `5cdbcf5f` on `fix/docket-uba.6-closed-grants`. Nothing pushed.

A `docket capacity` run from a linked worktree could substitute that worktree's ticket files for the configured main checkout. The fixture reproduces the false grant with a child closed only in main, while the linked checkout still sees it as open under the epic's Go. Slot reads now use the main checkout, including uncommitted closes. If main cannot be read, the reader does not fall back to the linked copy.

The window's startup poll shares the machine reader, but supplies its anchor from the configured project roots, not its launch directory. The Skills entry points to main, and there is no committed-copy fallback on that path. The journal confirms the six grants and immediate departures, but does not identify which process wrote them. No board, cutover or live slot data was changed. No window was opened.

## Try it

```sh
MISE_DISABLE_TOOLS=erlang,elixir,node XDG_DATA_HOME="$(mktemp -d)" \
  nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked \
  --test slots a_slot_read_in_a_worktree_does_not_grant_a_ticket_closed_in_main
```

The worktree read should report one free slot, no grant, and zero unclaimed tickets. Its scratch history should have no entry for the closed child.

## Commands and results

- `docket show docket-uba.6`, `docket help`, `docket --skill`, and `docket --version`: read the ticket and checked the local CLI. `docket doc path report docket-uba.6 --next` returned this path.
- `git log`, `git show --stat f0a9e26d`, `git diff 9424b46b f0a9e26d`, `git blame`, and `rg` on the slot/board/window paths: confirmed the prefix substitution predates #705 and traced the startup path. Read-only `rg` on `wait-history.jsonl` confirmed the grants at 03:56:15Z and the `left` records at 03:56:17Z. `git -C ~/dev/utils/skills reflog`, `log`, `show` and `diff` confirmed the closures landed after the incident and the example child had not been closed in the prior commit.
- A direct scratch CLI fixture command was refused by the owner-action guard and never ran. The coordinator confirmed using the existing Rust test fixture instead.
- Tooling setup: `nproc` returned 16; Cargo and Rust tests were capped at four jobs/threads. `type -a docket`, `mise ls rust`, `mise config ls`, `mise which` and `cargo --version` resolved the toolchain (`cargo 1.101.0`; `mise which` did not own the docket shim). An initial `nice -n 19 command …` invocation exited 127; the next invocation tried to install unrelated configured Erlang/Elixir tools and was stopped by PID. Subsequent runs used `MISE_DISABLE_TOOLS=erlang,elixir,node` and private `XDG_DATA_HOME` directories.
- Focused CLI fixture (command above): a direct Go did not reproduce because closing removes that Go. With inherited Go, it **failed** on `faad4385`: main granted nothing, but the linked reader returned a `new` grant, `free: 0`. It **passed** after the fix and again after the final capacity report edit.
- `cargo fmt --all` and `git diff --check`: passed. `cargo test -p docket-cli --no-default-features --locked --test slots`: all 128 passed.
- `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`: passed (6 capacity model tests, 4 CLI lock tests). `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`: passed (15 tests, including the 410,204-state search).
- `nice -n 19 bash scripts/gate.sh`: first stopped on the capacity report's line-count lint. After extracting the unchanged no-limit path, a fresh run with an empty private data directory passed every step (562 s), including workspace tests, the existing window slot tests, Cargo Deny and script tests. Logs are in the private build scratch directory at `/tmp/docket-uba6-build.ZjwqZD/`.
- `docket check`: valid, no errors; warnings were on existing tickets. `git add`, `git diff --cached --check`, `git commit`, `git diff faad4385...HEAD --check`, and `git status --short --branch`: passed; the branch is clean.
