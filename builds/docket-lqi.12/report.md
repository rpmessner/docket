# docket-lqi.12 — Command shortcuts and pasteboard

Linux gate passed. [Hosted macOS run 49413941128](https://github.com/rpmessner/docket/actions/runs/49413941128) passed in 4m23s at `8402cb8`: both locked CLI builds read the epic and workspace tests compiled with `--no-run`. **macOS test execution pending**: the coordinator will push the final test-only change with the test job after approval. Owner screen check pending. No Mac contact, native windows, captures, scratch terminals, browser preview, database or recording.

Branch `feat/docket-lqi.12-command-keys`; merge of `origin/feat/docket-dnc.37.3-split-desk` already up to date at `ea9ef12`. Commits:

- `403ef8b0d5c10952a90a4675364d7c8a50ad274f` — unlink the owned control socket on GPUI shutdown and Drop.
- `8402cb824b5c894fc18f6bfffad80d7a6e9006bc` — one platform binding table for editor and prose copy, Local and remote history, close and quit. GPUI 0.3.0 reports Command as `platform` and brackets as literal characters. Clipboard operations use GPUI; selection alone has no Mac primary or middle paste.
- `f857b84d46bd7981d40390f261a346ea990c25d1` — Clippy fix only: print the actual editor text if the cut assertion fails.

## Evidence

Focused `cargo test --locked -p docket-window` filters `command_editing`, `command_copy`, `command_history` and `command_close` first showed the old clipboard value, unwanted primary selection, wrong history positions/screens and unhandled Cmd-Q. `cargo test --locked -p docket-platform --features window control::server` first showed a stale socket on shutdown and a replacement removed on old Drop. Green reruns: 34 window tests (`-- command_ input_tests::history input_tests::selection input_tests::list`), 10 platform tests plus boundary. Main `docket check` valid with unrelated claim warnings. Untracked tickets left alone.

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: replaced disallowed Rc with a weak Arc callback, fixed Clippy assertions and formatting. Target selection and native mapping stay in platform. No new state machine or lint exemptions. `git diff --check` clean. No open standards findings.
- Spec M10: tested Unicode cut/copy/paste, selection without copying, Control vs Command, Option-arrows, unsent draft across history, remote history and close/quit dispatch. GPUI's test platform ignores actual quit; the owner must verify AppKit exit and pasteboard exchange. No open code findings. Not assessing gestures, launcher or native appearance here.
- Risk / handoff to docket-lqi.4: AppKit may terminate without unwinding the detached listener. `control.rs` now registers a weak quit hook via `server.rs`; `Endpoint::unlink` checks socket type and saved device/inode, remembers successful unlink and is shared with Drop. Real Unix socket tests `quit_unlinks_before_the_listener_drops_and_relaunch_survives_old_drop` and `old_listener_leaves_a_replacement_socket_alone` passed. No persistence, wire or config changes. The metadata check and unlink are separate syscalls, not protection against hostile concurrent swaps. Keep the private runtime and one listener per PID assumptions in M4; launch claims remain M4 work.

## Linux gate

First gate stopped on `assert_is_empty`; fixed and reran `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` on the final tree, exit 0. Existing missing evidence/recommendation warnings appeared in CLI tests. Final excerpt:

```text
test result: ok. 318 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.53s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (538 tests, 0 expectations)
Ran 10 tests in 0.317s

OK
```

## Try it

Owner only on `work_mac`: from the docket checkout containing this branch, paste this block. It runs two isolated launches and checks for leftover sockets after each exit.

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

On the first launch copy `café 🦀` in TextEdit, drag-select a ticket title in Docket without copying, then open List, focus search with `/` and press ⌘V. Expect `café 🦀`, not the title. Try ⌘A ⌘X ⌘V, then ⌘A ⌘C and paste back in TextEdit. Expect the same Unicode text. In search Option-arrows must not navigate; ⌘[ then ⌘] should return to List with the search intact. Drag-select prose and ⌘C to paste that selection into TextEdit. Close Docket with ⌘W, then quit the second launch with ⌘Q. Expect both `no socket left` lines and a shell prompt. Do not submit any owner action.