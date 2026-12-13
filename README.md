# docket

A fast local ticket tracker over plain Markdown ticket files, with a dependency graph, a
dashboard of what is building, and first-class questions for the person making decisions.

Run `docket help` for the command list, `docket ready --help` for examples,
or `docket --skill` for the agent workflow.

## Set up this checkout

With Rust stable and Cargo's bin directory (normally `~/.cargo/bin`) on `PATH`, run from the repo root:

```sh
cargo install --path crates/docket-cli --locked
docket --version
git config --local core.hooksPath .foreman/hooks
docket check
```

The hook setting applies to all worktrees of this clone.
The existing hook directory keeps its name; its pre-commit hook runs `docket check`.

Cargo installs a release build with `docket ui`. Add `--no-default-features` to the
install command for a CLI-only binary.

For CLI development, skip GPUI without replacing the installed binary:

```sh
cargo build --locked -p docket-cli --no-default-features
cargo test --locked -p docket-cli --no-default-features
```

Keep `-p docket-cli`: a workspace build also selects `docket-window` directly.
The project builds with or without sccache and mold. Configure them per machine
for dependency reuse across worktrees and faster linking. Keep each worktree's
`target` directory separate so parallel builds don't wait on the same lock.
