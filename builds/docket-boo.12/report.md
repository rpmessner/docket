# Named machine holds

Commit `158f37c0`; merged main `69088bbd` at `a41e2179`. The branch is clean and was not pushed.

In an approved scratch ticket's checkout, run `docket hold <id> --reason 'Run macOS checks' --waits-on machine:<name>` from Herdr. Use a name from `hc machine ls`. Home groups the hold under **Blocked → Dates and machines**. `docket release <id>` clears it. The preview binary is `target/docket-boo.12/docket` in the build worktree. `docket hold --help` lists the new form; `docket contract --json` does not.

The new CLI accepted a known, disconnected machine and refused an unknown name. The baseline CLI still reported the ticket as held with its original reason. A later plain hold did not inherit stale machine data. Hold and release left the public-project fixture's tracked files unchanged. Machine names live in Docket's private Git-common records.

Private Sway, made-up data: [before at `69088bbd`](evidence/machine-hold-before.png) · [after at `a41e2179`](evidence/machine-hold-home.png). The scratch windows are closed.

On Rust 1.101.0, `scripts/gate.sh` stopped at Clippy with the same eight findings as main. Both builds, all 2,799 workspace tests, `cargo deny`, the lint floor, the text guard, the Python suites, and `docket check` passed. The tests used a private on-disk `TMPDIR` after `/tmp` hit quota.
