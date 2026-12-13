# docket-dnc.19 — partial: sccache unavailable

CLI-only edits took 0.167 s versus 1.139 s before. The default install still opens the dashboard. The remaining acceptance item is a fresh worktree's sccache hit count: `which sccache mold` found neither; `command -v sccache` still failed after the gate. Coordinator owns per-machine setup. Once installed and configured, warm the cache with a workspace build, compare `sccache --show-stats` before and after `cargo build --locked --timings` in a fresh worktree with its own target. No cache gain claimed.

## Measurements

Wall seconds, one run per cell, populated Cargo registry, fresh target per column and per gate. `cargo -V` 1.100.1. Before = 65f2767; after = 5572090. CLI-only is an additional workflow, not the default. Small differences may be noise.

| Build | Before workspace | After workspace | After CLI only |
|---|---:|---:|---:|
| Cold | 26.383 | 23.665 | 3.356 |
| No change | 0.235 | 0.230 | 0.066 |
| Core edit | 1.429 | 1.103 | 0.353 |
| CLI edit | 1.139 | 0.809 | 0.167 |
| Window edit | 1.437 | 1.020 | excluded |
| Cold gate | 46.723 | 42.869 | workspace only |

Commands from docket-speed (before the changes for `before`, then after for `after` and `cli`):

```sh
mkdir -p target/before; cp -r crates Cargo.{toml,lock} target/before
(cd target/before && time cargo build --timings --locked && python3 ../measure.py)
time CARGO_TARGET_DIR=$PWD/target/gate-before scripts/gate.sh
for d in after cli; do mkdir target/$d; cp -r crates Cargo.{toml,lock} target/$d; done
(cd target/after && python3 ../measure.py)
(cd target/cli && python3 ../measure.py -p docket-cli --no-default-features)
time CARGO_TARGET_DIR=$PWD/target/gate-after scripts/gate.sh
```

Local scratch driver `target/measure.py` times `cargo build --timings --locked` plus any supplied flags with Python monotonic time. It skips cold if cold.log exists, runs unchanged, then appends `!` to one string per build cumulatively: core repository/write.rs `child ids exhausted`, CLI catalog.rs `Ticket title.`, window view.rs `Graph is not built yet.` Only copies changed. CLI skips the window edit. `rg 'gpui|docket-window' target/cli/*.log` found no matches. `readelf -p .comment target/before/target/debug/docket` and the same on target/after both showed LLD 23.1.5. Per coordinator, dropped mold; no comparison or linker override.

## Changes and review

- 4291c92: default `window` feature, optional dependency, CLI-only help and refusal, dependency regression test, build notes.
- 726fd4a: remove linker suggestion from README.
- 5572090: Ryan-approved `[profile.dev]` with `debug = "line-tables-only"` only.

Reviewed `git diff 65f276725a35957df04ccc8acb851b99c29a9da2...HEAD` and `git log 65f276725a35957df04ccc8acb851b99c29a9da2..HEAD --oneline`.

Standards: no lint, gate, window source, lockfile or ticket changes. No Critical or Important findings. Spec: `-p docket-cli --no-default-features` is required; workspace selects the window directly. Cache verification remains blocked as above. Risk: dev/test loses local variable debug info but retains line tables; release unchanged. No shared target or required wrapper. Default install and workspace gate verified. No other scope set aside. Repo changes ready; ticket remains partial.

## Verification

`CARGO_TARGET_DIR=$PWD/target/gate-before cargo test -p docket-cli --test help cli_only_build --locked` failed before the feature on `unexpected CLI dependency: docket-window`. `cargo test --locked -p docket-cli --no-default-features` passed afterward, including the dependency test. `target/debug/docket help` marked ui unavailable; `target/debug/docket ui` exited 2 with rebuild guidance.

`cargo install --path crates/docket-cli --locked --root "$PWD/target/install"` succeeded (temporary bin not on PATH, as intended). `target/install/bin/docket ui & pid=$!` then `hyprctl -j clients | jq --argjson pid "$pid" '.[]|select(.pid==$pid)|{pid,mapped,title,address}'` showed PID 1201993, mapped true, title docket. `hyprctl dispatch closewindow "pid:$pid"` rejected legacy syntax; terminated only that child with `kill "$pid"; wait "$pid"`. `hyprctl -j clients | jq 'any(.[];.pid==1201993)'` returned false. No input or capture.

Both cold gates exited 0. Final gate after review: `target/final.log` in build worktree; window checked, all Rust suites passed, including CLI dependency test. `docket check` valid, `git status -sb` clean. Final output:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (79 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.227s

OK
```
