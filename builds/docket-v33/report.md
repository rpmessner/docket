# docket-v33 build report

Built on `feat/docket-v33-delete-remote` at `516dcad01b377d6bf538f74ffcd57fc46cf23053`. The branch includes #666, #701 and #702. Nothing was pushed.

Removed the remote window readers, pairing courier, signed approval code, CLI commands and their tests. Kept the local Needs you count, Herdr routing, enrolled updates and coordinator-plus-chat launch. The #702 merge preserves Antigravity launch and resume through the local Herdr helpers; its two remote-only files remain deleted. Old v2 receipts stay on disk and grant nothing. A new local v1 approval still works at the same head without replacing the old file.

## Gate runs

Both used Rust 1.101.0. Neither is a full gate pass. On both runs format, warning-denied Clippy and the no-desktop build passed. The workspace test step stopped on the one known empty-data failure, `input_tests::pull_buttons::owner_unfixable_picture_offers_send_back` (`saved.is_some()`); each run passed the other 1,140 window tests. At the final head, the retired-receipt regression, exact-head CLI and window Approve tests, linked-merge model, local Antigravity routing tests and top-bar tests passed.

```sh
nice -n 19 env MISE_DISABLE_TOOLS=erlang,elixir MISE_DATA_DIR="$HOME/.local/share/mise" TMPDIR=/var/tmp/docket-v33-verify/tmp XDG_DATA_HOME=/var/tmp/docket-v33-verify/gate-data CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh >/var/tmp/docket-v33-verify/gate-56820ec4.log 2>&1 &
nice -n 19 env MISE_DISABLE_TOOLS=erlang,elixir MISE_DATA_DIR="$HOME/.local/share/mise" TMPDIR=/var/tmp/docket-v33-verify/tmp XDG_DATA_HOME=/var/tmp/docket-v33-verify/merged-data CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh >/var/tmp/docket-v33-verify/gate-516dcad0.log 2>&1 &
```

At `516dcad0`, all five steps after the failed workspace test passed when run separately. These were the exact commands, in this environment:

```sh
export MISE_DISABLE_TOOLS=erlang,elixir MISE_DATA_DIR="$HOME/.local/share/mise" TMPDIR=/var/tmp/docket-v33-verify/tmp XDG_DATA_HOME=/var/tmp/docket-v33-verify/merged-data CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3
nice -n 19 /usr/sbin/mise exec -- cargo deny --locked check >/var/tmp/docket-v33-verify/deny-516dcad0.log 2>&1
nice -n 19 python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml >/var/tmp/docket-v33-verify/lint-floor-516dcad0.log 2>&1
nice -n 19 scripts/guard-text.sh >/var/tmp/docket-v33-verify/guard-text-516dcad0.log 2>&1
nice -n 19 python3 -m unittest discover -s scripts -p 'test_*.py' >/var/tmp/docket-v33-verify/script-tests-516dcad0.log 2>&1
nice -n 19 python3 -B -m unittest discover -s scripts/mac >/var/tmp/docket-v33-verify/mac-tests-516dcad0.log 2>&1
```

All returned 0. The Mac script suite reported one skip. The initial bare `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` timed out waiting for mise's Erlang install lock; the check passed with the gate environment above.

Other checks on the final head:

- `docket check > /var/tmp/docket-v33-verify/docket-check-516dcad0.json` passed with no errors and 48 tracker warnings.
- `git diff --check origin/main...HEAD` passed. `python3 -B -m unittest discover -s .agents/skills/verify-merge` passed its four harness unit tests; this was not the cross-guard harness.
- `target/debug/docket remote snapshot --json`, `target/debug/docket pull pair --list` and `target/debug/docket help pull unpair` each returned `unknown_command` with exit 2, as expected.

## Try it

Run the built `target/debug/docket ui` with the scratch config at `/var/tmp/docket-v33-verify/scratch/config` and the scratch runtime, state and data dirs; there is one made-up work proposal. The top bar should show **Needs you 1**. The `normal_topbar_only_shows_this_machines_decisions` test also clicks Needs you and checks that the all-projects desk opens. The live scratch window opened on Hyprland workspace 15 using the recorded fake Herdr and GitHub clients. `ui state` returned one work approval, and [the captured top bar](/var/tmp/docket-v33-verify/scratch/needs-you-516dcad0-topbar.png) showed the badge. The scratch window was closed; the owner's window was not used.
