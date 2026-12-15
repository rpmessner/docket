# docket-lqi.12 — Command shortcuts and pasteboard

Linux gate passed. `feat/docket-lqi.12-command-keys` is clean at `27fa518d266a89065c0130cb06875cd7fe29feb1`. Its parents are `fa9b0dc` and `648129aa4ec183250c38460087e1628f2d829632` (current `origin/feat/docket-dnc.37.3-split-desk`, confirmed by `git merge-base --is-ancestor`). No push, PR, or ticket close.

- `403ef8b` releases the owned PID socket on GPUI shutdown and Drop.
- `8402cb8` maps Command-A/C/X/V in editors, Command-C for selected prose, Command-[ and Command-] for Local and remote history, Command-W for close and Command-Q for quit. Selection alone leaves the Mac clipboard alone. `f857b84` improves a cut assertion.
- `27fa518` resolves five merge conflicts. It retains platform headless text and primary-selection checks, far pull tests, and machine-form focus guards. Close and quit remain available even when the form owns input. The remote history fixture now clicks Work approvals.

## Standards

Reviewed the slice from `ea9ef12f677fba1a61ea8a9ca5c19265b242c379` and isolated its final 14-file diff against `648129a`. One binding table in `docket-platform` translates GPUI keys; `gpui_platform_macos` 0.3.0 `events.rs` sets `platform: command` and excludes Command from printable key characters. No new mode, lint exception, protected-file or dependency change relative to integration. Dropped the redundant primary-selection constant in favor of the integrated test helper. `git diff --check` clean. No open findings.

## Spec

M10: first focused run failed 1 of 43 at `input_tests/machines.rs:734`: the old Go click target no longer exists. Fixed the label, retaining assertions on the Go screen and active machine. All 43 passed on rerun (`cargo test --locked -p docket-window -- command_ input_tests::history input_tests::selection input_tests::list input_tests::machines`). Tests cover Unicode copy/cut/paste, explicit prose copy, unchanged clipboard on selection, both modifier maps, Option-arrows, unsent answer across history, remote navigation and W/Q dispatch. No open code findings. Gestures, launcher and appearance are separate slices.

## Risk

The quit callback holds a weak reference, not another listener owner. `control.rs` checks socket type and device/inode before unlink and remembers successful removal. Level 4 proof: `cargo test --locked -p docket-platform --features window` passed 21 tests plus boundary, including `quit_unlinks_before_the_listener_drops_and_relaunch_survives_old_drop` and `old_listener_leaves_a_replacement_socket_alone` using real Unix sockets. No wire, persistence or config changes. Residual M4 assumption: private runtime and one listener per PID; metadata check and unlink are separate calls, not protection against a hostile simultaneous swap. No unresolved Critical or Important findings.

## Final Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the first run. CLI tests printed missing evidence/recommendation warnings. Main checkout `docket check` valid; unrelated claims flagged for docket-4bo.13 and docket-icl. Commit hook also reported unrelated ticket warnings for docket-akf and docket-e7x. Final output excerpt:

```text
test result: ok. 423 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 78.78s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (757 tests, 0 expectations)
Ran 10 tests in 0.251s

OK
```

## Not verified

Coordinator to run hosted macOS on this head. Earlier [run 49413941128](https://github.com/rpmessner/docket/actions/runs/49413941128) at `8402cb8` built both CLI variants and compiled workspace tests without running them. It does not verify this merge. GPUI's test platform ignores native quit. AppKit key delivery, cross-app pasteboard, actual exit and socket release on the Mac need the owner check. No Mac contact, windows, captures or scratch terminals. Browser preview, database and recording do not apply.

## Try it

Owner only: from the Mac docket checkout containing this merge, paste this block for one isolated two-launch check:

```sh
(
  set -eu
  trial=$(mktemp -d /tmp/docket-keys.XXXXXXXX)
  export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state"
  export XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\nnotifications = false\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  for key in W Q; do
    echo "Finish this launch with Command-$key"
    cargo run --locked -p docket-cli -- ui
    test -d "$trial/docket" && test -z "$(find "$trial/docket" -name '*.sock' -print)" || exit 1
    echo "Command-$key: no socket left"
  done
)
```

On launch one, copy `café 🦀` in TextEdit. Drag-select a Docket title without copying. Open List, press `/` then ⌘V: expect `café 🦀`, not the title. Press ⌘A ⌘X ⌘V then ⌘A ⌘C and paste back in TextEdit: expect the same text. In search, Option-arrows should not navigate; ⌘[ then ⌘] should return to List with the search intact. Select prose and ⌘C; paste that selection in TextEdit. Close with ⌘W, then quit launch two with ⌘Q. Expect both `no socket left` lines and a shell prompt. Do not submit an owner action.
