# docket

A fast local ticket tracker over plain Markdown ticket files, with a dependency graph, a
dashboard of what is building, and first-class questions for the person making decisions.

## Set up this checkout

With Rust stable and Cargo's bin directory (normally `~/.cargo/bin`) on `PATH`, run from the repo root:

```sh
cargo install --path crates/docket-cli --locked
docket --version
git config --local core.hooksPath .foreman/hooks
docket check
```

Cargo installs a release build. The hook setting applies to all worktrees of this clone.
The existing hook directory keeps its name; its pre-commit hook runs `docket check`.
