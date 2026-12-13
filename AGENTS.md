## Tickets and documents

In this repo, use `docket` instead of the shared ticket commands. See README.md for setup.
Use `docket ready`, `docket show <id>`, `docket new <title>`, `docket update <id> --status in_progress`,
`docket note <id> <text>` and `docket close <id> --reason <reason>`. Run `docket check` after edits.
Keep ticket files compatible with other readers: no `stage` key or `questions/` directory yet.

Before writing a build document, run `docket doc path <kind> <id> --next`; for a note, run
`docket doc path note <kind> <slug>`. Use the returned path in the main checkout.

## State machines

Use `docket_fsm::machine!` once per module (see `docket-core/src/status.rs`).
Declare every state/event pair exactly once, including refusals. Apply `step`'s
returned effects outside the machine. Use `TABLE` for tests and `mermaid()` for diagrams.

## Rust gate

Run `scripts/gate.sh` from a checkout with mise Rust stable, Python 3.11+ and
cargo-deny 0.22.3 installed (`command /usr/sbin/mise exec -- cargo install cargo-deny --version 0.22.3 --locked`).
The gate runs:

```sh
command /usr/sbin/mise exec -- cargo fmt --all --check
CARGO_BUILD_WARNINGS=deny command /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked
INSTA_UPDATE=no command /usr/sbin/mise exec -- cargo test --workspace --locked
command /usr/sbin/mise exec -- cargo deny --locked check
python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml
scripts/guard-text.sh
python3 -m unittest discover -s scripts -p 'test_*.py'
```

All crates inherit `[workspace.lints]`. Core has no terminal, window, async runtime,
database or network dependencies. CLI and window may depend on core; core never
imports them, and window never imports CLI. The window is a dependency-free stub;
GPUI 0.3 (see branch `probe/gpui-window`) is not built by this gate.

For a justified pixel-arithmetic exception, use a narrowly scoped
`#[expect(clippy::float_arithmetic, reason = "<why this operation is safe>")]`
at the actual operation, naming only the lints that fire. No speculative
exceptions exist. The floor permits these attributes, but the text guard's
expectation baseline is zero: increasing it requires Ryan's approval and a
protected-config change. Unneeded expectations fail the gate. Do not relax the
workspace table or use `#[allow]`.

The lint floor and text guard are local checks, not their own root of trust.
The external commit-hook protection is pending coordinator installation.
Mise selects the moving `stable` channel; toolchain updates can change lint output.
