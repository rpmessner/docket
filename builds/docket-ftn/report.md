# docket-ftn: local setup

Ready for coordinator verification. Commits on `feat/docket-ftn-local-setup`: `697ef31` implementation and tests, `bb81a6b` README, specs and wizard removal, `b6df88e` help example limit. No push. The worktree's pre-existing ticket edit remains unstaged. No scratch terminals or windows to retire.

`docket repo add --owner` pairs the owner's direct action with the existing `repo request`, `status` and `withdraw` commands. `init` still creates project files, not machine config. Setup discovers this checkout, uses the platform config path and the same locked append as window Add, then runs the check handler. A failed check reports exit 2 without undoing the listing. No requests are consumed. Bare `docket`, local `ui` and `coordinator` now name the missing config and the command. Explicit help and the remote snapshot protocol keep working without config.

## Try it

From this build checkout after the gate, in a shell:

```sh
(
  set -e
  bin="$PWD/target/debug/docket"
  scratch=$(mktemp -d)
  export HOME="$scratch" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data" XDG_RUNTIME_DIR="$scratch/run"
  mkdir "$XDG_RUNTIME_DIR"
  git init -q "$scratch/demo"
  cd "$scratch/demo"
  "$bin" init --prefix demo
  "$bin" || test $? = 2
  "$bin" repo add --owner
  "$bin" repo add --owner
  "$bin" repo status
)
```

Expect the missing-config hint, then `Added to` and `Already listed in` with the same paths, `tickets valid` twice, and `Added`. This is CLI-only; no preview, database, browser or recording.

On a new machine with docket installed, inside the ticket checkout:

```sh
docket repo add --owner
```

## Standards

Reviewed `ef4412100a67f01591d664a8adebcd3f123a2ff4...HEAD` in session. Fixed: `catalog.rs` had four repo examples where the help contract permits two or three. Clippy caught untyped JSON and direct fixture writes during development; replaced both. No open findings. No new lifecycle or changes to the request state machine.

## Spec

Before the change `repo add` failed as unknown and `coordinator` without config returned 0 with only an offline global route. CLI tests cover fresh setup, settings/comments/order, existing home-relative membership, malformed config, owner refusal, outside Git, repeat checks including a broken ticket, and missing config. Compared JSON checks to actual `docket check`. Removed the named remote wizard. No open findings.

## Risk

The shared config writer still locks and validates before publication, and skips publishing a no-op. Running the built CLI under a pseudo-terminal produced `Added to` then `Already listed in` and `tickets valid` twice. Same inode and mtime after repeat and after holding `config.lock` with flock (exit 2); `repo status` reported Added. Bare CLI and local UI without config both exited 2 before launch. A first dynamic-path probe was refused by the guard; used the prescribed literal scratch paths. No open findings. Not tested on macOS hardware or over a remote connection; platform boundary and headless snapshot tests passed locally. No remaining build work.

## Gate

`docket check` in main: valid, no errors. `git diff --check` clean. First gate caught the example limit above. After fixing, `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output: `/tmp/docket-ftn-probe-697ef31/final.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (500 tests, 0 expectations)
Ran 10 tests in 0.277s
OK
```
