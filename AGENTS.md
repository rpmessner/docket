## Tickets and documents

In this repo, use `docket` instead of the shared ticket commands. See README.md for setup.
Run `docket help` for commands and `docket --skill` for the agent workflow.
Run `docket check` after edits.
Tickets and notes live in Git. Questions, steps, holds, Go marks and the repo build limit live in `<git common dir>/docket/`. Use docket commands, never copy records into branches.
Derived data (indexes and caches) must be rebuildable and is never the source of truth.
Keep ticket files compatible with other readers: no `stage` key or `questions/` directory yet.

Before writing a build document, run `docket doc path <kind> <id> --next`; for a note, run
`docket doc path note <kind> <slug>`. Use the returned path in the main checkout.

## Coordinating

Use `dispatch` for the build loop. See `docs/coordinator.md` for Docket's branches, pictures,
and owner-window installation.

## State machines

Use a state machine for complicated flows with interacting states and events, or with retries
and timeouts. Keep a status field, toggle, or short linear flow as plain code.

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

`gate.sh` first takes one of the machine's gate slots (`scripts/gate_slot.py`: CPU count / 5,
extra slots only while the load average is below the CPU count), so gates from different
checkouts run side by side without an outer lock. Each check prints `gate: <step> <s>s`.
`DOCKET_GATE_SLOTS` overrides the count.

All crates inherit `[workspace.lints]`. Core has no terminal, window, async runtime,
database or network dependencies. CLI and window may depend on core; core never
imports them, and window never imports CLI. The gate builds GPUI through the window
crate. For CLI-only iterations, run `cargo test -p docket-cli --no-default-features --locked`.
The default `window` feature keeps `docket ui` in normal installs.

For a justified pixel-arithmetic exception, use a narrowly scoped
`#[expect(clippy::float_arithmetic, reason = "<why this operation is safe>")]`
at the actual operation, naming only the lints that fire. No speculative
exceptions exist. The floor permits these attributes, but the text guard's
expectation baseline is zero: increasing it requires the owner's approval and a
protected-config change. Unneeded expectations fail the gate. Do not relax the
workspace table or use `#[allow]`.

The lint floor and text guard are local checks, not their own root of trust.
The external commit-hook protection is pending coordinator installation.
Mise selects the moving `stable` channel; toolchain updates can change lint output.

## Scratch windows

A window opened for a check must not land on the screen the user is working on or take focus. On Hyprland
start it on workspace 15 (the fifth workspace of DP-2, kept free for this), silently:

```sh
W=15
hyprctl eval "hl.exec_cmd('env XDG_RUNTIME_DIR=/abs/run XDG_STATE_HOME=/abs/state WAYLAND_DISPLAY=/abs/wayland-socket /abs/path/docket ui', { workspace = '$W silent' })"
```

Hyprland starts the program: pass every variable with `env`, use absolute paths, and avoid single quotes
inside the command. An isolated `XDG_RUNTIME_DIR` is for docket only; never run `hc` with it changed.

Close a scratch window as soon as its check is done. Before reporting, confirm none of yours remains:
`hyprctl clients -j | jq '.[]|select(.class=="docket")|.pid'`, then match each PID's `XDG_RUNTIME_DIR` in
`/proc/<pid>/environ` to your scratch folder. A window left open for the user to try is named in the report.
