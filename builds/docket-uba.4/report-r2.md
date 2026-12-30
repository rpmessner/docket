# Review fix

Final head: `d49561cc46391080e5ed45cd4724d959677e234c`.

Foreman now puts the merged PR URL on the close-out hold. The card stays in Review and the slot is released. Reading the merged PR again clears ordinary approval holds, not the Foreman close-out hold. The regression test checks the Pull kind, URL and unchanged Review card on repeated reads. Before the fix it failed with `Some(Rescope)` instead of `Some(Pull)`.

## Checks at final head

The commands below ran in the build worktree with `TMPDIR=/var/tmp/docket-uba4-r2.BDlb0Y/tmp`, `XDG_DATA_HOME=/var/tmp/docket-uba4-r2.BDlb0Y/final-head-data`, `MISE_DISABLE_TOOLS=elixir,erlang,node`, `RUSTUP_TOOLCHAIN=1.101.0`, `CARGO_BUILD_JOBS=3` and `RUST_TEST_THREADS=3`.

These commands passed in full:

```sh
/usr/sbin/mise exec -- cargo fmt --all --check
nice -n 19 env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked
nice -n 19 env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features
nice -n 19 cargo +1.101.0 test -p docket-cli --no-default-features --locked --test connect --test receipt --test steps
docket check
```

The focused suite passed all 125 tests, including the close-out regression and the ordinary Pull hold cleanup test.

## Full gate and remaining steps

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` ran before commit against the same tree (`4ff833c1b8dfb0bb39240322f2886a0e1b66a699`), with `XDG_DATA_HOME=/var/tmp/docket-uba4-r2.BDlb0Y/gate-data` initially empty. It **failed** in `env INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --workspace --locked`: 2,833 tests passed and `owner_unfixable_picture_offers_send_back` failed at `saved.is_some()`, the same assertion reproduced on clean main in round 1. Do not record the full gate or workspace test command as passing.

Every step after the workspace test passed when run separately. These are the exact commands, also rerun at final head:

```sh
nice -n 19 /usr/sbin/mise exec -- cargo deny --locked check
python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml
scripts/guard-text.sh
python3 -m unittest discover -s scripts -p 'test_*.py'
python3 -B -m unittest discover -s scripts/mac
```

The Mac suite reported one skip and exited zero. Logs: `/var/tmp/docket-uba4-r2.BDlb0Y/`.
