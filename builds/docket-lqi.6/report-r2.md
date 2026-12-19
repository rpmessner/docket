# docket-lqi.6 — macOS idle reload

**Already integrated in PR #165 (`747a923`).** `git merge --ff-only origin/feat/docket-dnc.37.3-split-desk` advanced `feat/docket-lqi.6-idle-reload` 308 commits from `c8a917e` to `648129aa4ec183250c38460087e1628f2d829632`. Both tips now match locally, with no conflicts, tracked edits, new commits or remaining PR diff. No push or ticket change. The visible Mac check remains open.

## What runs

`a6fd183`, `fff1b9e` and `bfdfa5c` added a snapshot watcher, approved dependencies, native FSEvents and documentation. `crates/docket-platform/src/mac_watch.rs` watches parent trees so moving a watched directory wakes the reader. Missing paths arm the nearest existing directory. It checks for replacement or creation during registration. Adding a new stream never interrupts an existing one. Ordinary events match registered directories or immediate children; rescan flags and empty batches bypass that filter. A pending edit survives a read. A stream failure reaches the window as a notice without clearing readable tickets.

Integration kept protected reads separate and brought in `bc24e02` from docket-lqi.22: deterministic path filtering and burst assertions, plus a full-minute diagnostic rather than a failing native idle threshold. No production watcher change since the first report. No dependency resolution or protected edits were needed. The macOS window still uses optional `docket-fsm` and `notify` with `macos_fsevent`; the test dependency and exact `notify@8.2.2` CC0-1.0 exception remain.

## Evidence

At `648129a`, `cargo metadata --locked --format-version 1` succeeded. `cargo test --locked -p docket-platform --features window` passed 18 unit tests and the boundary test on Linux. The four inotify edit-to-reread times were 40.10–40.13 ms including batching. `docket check` in main returned valid, with unrelated claim warnings for docket-4bo.13 and docket-icl.

Historical Darwin evidence, not a run on this head:

- [Run 49444995420](https://github.com/rpmessner/docket/actions/runs/49444995420), recorded in the first report: platform 12 passed; other CLI and window suites had failures. Edit through wake, 40 ms batching, rearm and fixture reread: tickets 50.85 ms, config 52.90 ms, requests 54.76 ms, Git-common-dir go records 51.88 ms. Isolated watcher process over 60.003 s: no wakes, `/bin/ps` CPU delta 10 ms (~0.017% of one core), RSS 7376 → 7680 KiB.
- [Run 49459961811](https://github.com/rpmessner/docket/actions/runs/49459961811) at `28696d2`, recorded in `builds/docket-lqi.22/report.md`: build and tests passed, including 19 platform passes counting the idle child. Both watcher files match this head. In 60.003 s: 2 wakes, CPU delta below reporting resolution (0 ns reported), RSS 7344 → 7728 KiB. Late setup events can wake the watcher.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Fixture warnings: missing evidence and recommendation. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (747 tests, 0 expectations)
Ran 10 tests in 0.314s

OK
```

## Review

No diff against the merged base. Reviewed the M6 changes in `ea9ef12f677fba1a61ea8a9ca5c19265b242c379...HEAD` and current callers, excluding unrelated integration work.

- **Standards — ready.** `mac_watch.rs:14` declares Watching, Dirty and Failed with all event pairs; effects run outside `step`. The target split in `lib.rs` keeps native calls in platform. Linux `watch.rs` is unchanged. No open findings or fixes needed this round.
- **Spec — owner verification pending.** `model.rs:283–305,332–345` arms before loading; `lib.rs:169–182` in the window reports failure or batches before replacing the snapshot. Four-source tests cover edits before waiting, atomic replacement, deletion, root rename, recreation and subsequent creation. Overflow injects a notify rescan flag with an unmatched path, not a real kernel drop. No open code finding.
- **Risk — ready for owner trial.** The signal stores pending state under a mutex and releases it before waking. `a_burst_wakes_the_idle_reader_once` passed (100 irrelevant callbacks → zero wakes, 100 matching callbacks → one); `stream_failure_is_not_overwritten_by_later_events` passed. No persistence, wire, public signature or config format change. Review the printed idle cost on future hosted runs because it is no longer a threshold assertion.

## Not verified

No fresh Darwin run, actual kernel overflow, whole-window idle CPU/RSS, or visible edit-to-paint timing. No Mac contact, window, capture, scratch terminal, preview, browser, database or walkthrough. The owner fixture below was not executed here. It uses a complete proposal and Work approvals because new unapproved tickets now start in Backlog.

## Try it

Owner only: in the Mac checkout at `648129a`, paste this block. In Local → demo → Work approvals, find **Before edit**. Press Return in the terminal without touching the window again. Expect **After edit** within one second, without a file-watching warning or relaunch. Close the window normally.

```sh
(
  set -eu
  cargo build --locked -p docket-cli --target-dir target
  bin="$PWD/target/debug/docket"
  trial=$(mktemp -d /tmp/m6.XXXXXXXX)
  export PATH=/usr/bin:/bin:/usr/sbin:/sbin
  export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state"
  export XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
  git init -q "$trial/demo"
  cd "$trial/demo"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  "$bin" init --prefix demo
  "$bin" new 'Before edit' --body '## For you
Check automatic refresh.
## Why now
Verify the Mac watcher.
## Touches
One disposable ticket.
## Leaves alone
Real repositories.
## How to check
Watch the title change.
## Risk or cost
Temporary files only.
## Visual change
No'
  id=$(basename tickets/demo-*.md .md)
  "$bin" ui &
  app=$!
  printf 'When Before edit is visible, press Return here.\n'
  read -r answer
  "$bin" update "$id" --title 'After edit'
  wait "$app"
)
```
