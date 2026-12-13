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

## Watch a window

Run `docket ui`, then in another shell:

```sh
docket ui state
docket ui send graph
docket ui shot graph.png
docket ui events --summary --follow
```

`docket help ui send` lists the read-only actions. Each process listens on
`$XDG_RUNTIME_DIR/docket/<pid>.sock` (0600). With multiple windows, set
`DOCKET_WINDOW_PID` to choose one. No command starts a missing window.
`shot` uses GPUI's headless renderer with the live view, not a desktop capture.
The caller creates a new file. Pan is in hundredths of a logical pixel.

Window activity stays in `$XDG_STATE_HOME/docket/events.jsonl` (default
`~/.local/state/docket/`). At 4 MiB the window keeps one previous file as
`events.jsonl.1`. Both are shared by all windows. Filter by `pid` and `time`
(Unix milliseconds). Records include repo names, ticket and epic IDs, pointer
actions, navigation, sizes, and reloads or view builds through paint over 50 ms.
A wheel burst ends after 150 ms of quiet or a new action. Scroll records give
net delta and final pointer position; graph wheel bursts give the final zoom
and pan instead of per-tick events. Drag ends include movement in logical
pixels and resulting pan. `--summary` prints one line per action, skipping
resize noise and duplicate hits. Omit it for raw JSON lines.
No typed text or ticket contents are logged. Delete both files to clear history.

## Build options

Cargo installs a release build with `docket ui`. Add `--no-default-features` to the
install command for a CLI-only binary.

For CLI development, skip GPUI without replacing the installed binary:

```sh
cargo build --locked -p docket-cli --no-default-features
cargo test --locked -p docket-cli --no-default-features
```

Keep `-p docket-cli`: a workspace build also selects `docket-window` directly.
The project builds with or without sccache. Configure it per machine to reuse
compiled dependencies across worktrees. Keep each worktree's `target` directory
separate so parallel builds don't wait on the same lock.
