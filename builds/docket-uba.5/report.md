# Board cutover

Build head `aab4f871a2128c2f3b6bc3ac37a096707a03502d` on `feat/docket-uba.5-board-switch`, with `origin/main` at `9424b46b` (#703). The branch is committed, not pushed. **The live project was not switched.**

`docket column switch` requires the owner to confirm legacy launchers are stopped, provide an unchanged preview, and resolve every uncertain card. Switched projects use saved columns for admission and reject the legacy work controls. Unswitched projects still use the legacy readers. Questions, receipts, live runs, and closed ticket history are not rewritten. Epics and planning maps group work without appearing as cards. Deferred tickets stay in Backlog, even with stale Go or an experimental Ready move.

## Try it without switching

From Docket’s main checkout, run `/var/tmp/docket-uba.5-t109m/docket-aab4f871 column preview --json`. The captured output is `/var/tmp/docket-uba.5-t109m/preview-aab4f871.json`. The owner chose Backlog for `docket-nwi.70` and `.71`; those answers are in `/var/tmp/docket-uba.5-t109m/resolutions.json`. `docket-boo.13` still needs a decision: it is open with both a recent deferral and direct Go. The merged #703 is no longer uncertain. Before any live switch, refresh the preview and retire or upgrade consumers of `ready --go`. The owner runbook is `docs/coordinator.md`.

Scratch replays covered a live worker, an open pull and its exact-head receipt, refused stale and unresolved previews, slot grants coming only from Ready, wait and clear, and reopening a formerly closed card. The seven rendered board regressions passed. No scratch window is open.

## Checks at `aab4f871`

Rust 1.101.0, with an initially empty private `XDG_DATA_HOME`:

```sh
nice -n 19 env TMPDIR=/var/tmp/docket-uba.5-t109m/tmp XDG_DATA_HOME=/var/tmp/docket-uba.5-t109m/gate-data-9 MISE_DATA_DIR="$HOME/.local/share/mise" MISE_DISABLE_TOOLS=elixir,erlang,node MISE_RUST_VERSION=1.101.0 CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

| Exact check command | Result |
| --- | --- |
| `command /usr/sbin/mise exec -- cargo fmt --all --check` | Pass |
| `env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked` | Pass |
| `env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features` | Pass |
| `env INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --workspace --locked` | Fail: only the known `docket-4u1` case, `owner_unfixable_picture_offers_send_back`. Window: 1,142 passed, 1 failed. |
| `/usr/sbin/mise exec -- cargo deny --locked check` | Pass |
| `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` | Pass |
| `scripts/guard-text.sh` | Pass |
| `python3 -m unittest discover -s scripts -p "test_*.py"` | Pass, 116 tests |
| `python3 -B -m unittest discover -s scripts/mac` | Pass, 36 tests (1 skipped) |
| `docket check` | Pass, no errors |
| `git diff origin/main...HEAD --check` | Pass |

The gate stopped at the test failure. Deny and the remaining checks ran separately with the same toolchain and `/var/tmp/docket-uba.5-t109m/verify-data-final` as `XDG_DATA_HOME`. Logs: `/var/tmp/docket-uba.5-t109m/gate-9.log` and `/var/tmp/docket-uba.5-t109m/verify-aab4f871.log`.

Before merging #703, `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` passed 6 model cases and 4 binary lock tests, and `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` passed 15 cases at `352db23c`; see `/var/tmp/docket-uba.5-t109m/verify-352db23c.log`. These are not final-head gate entries.
