# docket-1ph.11: hide unavailable issue chat

## What changed

The local Docket window hides **Chat about this** and **Retry chat** when the selected launcher cannot start issue chats. One notice below the top bar tells the owner to update Skills and reopen Docket. Question, step, pull request, and ticket reader controls share the same check. **Open chat** still focuses a verified live chat. If that chat has ended, the focus action does not start another one on an unsupported launcher. Supported launchers keep the existing retry flow.

The window reads the declaration at startup without starting `coordinator-start`. It checks the effective executable, including project overrides, and uses the matched path for new issue chats. `crates/docket-platform/src/herdr.rs` resolves the executable in launch PATH order and skips files Docket cannot execute. The core gets the declaration path from `consumer_contract.json`. The CLI uses the same launcher reader, with the guard-hook reader unchanged.

## Skills handoff

For `sk-xr6.73` and `docket-nwi.47`: after verifying that the installed launcher accepts `--issue TICKET --headless --json`, have the Skills installer write this to `~/.config/docket/consumer-contract/launcher.json`:

```json
{"version":1,"executable":"/absolute/path/to/coordinator-start","issue_chat":true}
```

The exact new keys are `executable` (absolute path) and `issue_chat` (boolean). The contract line is the `LauncherDeclaration` doc comment in `crates/docket-core/src/consumer_contract.rs`. This does not bump the dispatch contract. `{"version":1}` remains valid, triggers no dispatch-launcher warning, and does not advertise issue chat. Unknown keys still fail validation. No Skills files changed in this build.

## Evidence

Design: docket-1ph.11 docket-q-e56d7e6fe74758e8 f8e85eab4f96d0641b30419090c8df66135e43f9cd7fe39e15ce7adb994c9631 Hide chat, notice at top

Captured: f8e364126ac4675e58befc9342632ba623d49a88 fb113c28678c6797f01659f24104ad9dfa4a717c

[Evidence manifest](evidence/manifest.json) has all six before/after pairs. The private headless Sway windows used synthetic Atlas tickets and fake `gh`, `hc`, and `coordinator-start`. The base offered **Chat about this** with a version-only declaration. The final window hid it and showed one notice in both widths and themes. **Approve on Local** and **Accept** kept their card positions. The four supported card crops matched before pixel for pixel. The launcher log stayed empty in every capture. Changing the declaration between the pull request and question captures did not affect the open window. All capture processes exited. No owner window was opened or driven.

- Window RED: `cargo test -p docket-window --locked unsupported_launcher_hides_chat_on_the_review_cards -- --nocapture` failed on the still-visible chat action in `pull-1198`. GREEN: `cargo test -p docket-window --locked input_tests::chat -- --nocapture` passed 3 tests. The interaction test checks an unmatched project override, the default PATH, transient retry, verified live focus, and no launch if an unsupported window's live chat ended.
- CLI RED: `cargo test -p docket-cli --locked --test contract ready_go_accepts_only_the_named_launcher_additions -- --nocapture` failed because the old reader warned on the new keys. GREEN: `cargo test -p docket-cli --locked --test contract` passed all 4 tests, including the original warning test.
- Platform RED: `cargo test -p docket-platform --features client --locked launcher_search_skips_non_executable_path_entry -- --nocapture` selected the first, non-executable file before the permission check. The same test passed after the check. `cargo test -p docket-platform --locked --test boundary` passed on the final code.
- The main checkout's `docket check` returned `valid: true` and no errors. It reported 45 existing ticket and claim warnings. `git diff --check` passed against the brief base.

## Try it

From the build worktree, run:

```sh
python3 .pi/chat-evidence.py target/debug/docket .pi/chat-shots/try-old 658 unsupported
python3 .pi/chat-evidence.py target/debug/docket .pi/chat-shots/try-supported 658 supported
```

Open `pull.png` and `question.png` in the two output folders. `try-old` has the notice and no chat action. `try-supported` has the chat action and no notice. The script seeds the fake repo and declaration and closes the private Sway session before returning. This is a native window, so there is no devserve unit, URL, browser walkthrough, preview database, or video.

## Review notes

- **Standards.** The review compared against the brief base `3357f7ebe29c6ac73166ee125180968cb61484cd` and separated the fast-forward to `f8e36412` from the feature commits. Fixed the first gate's platform-boundary finding: executable permissions now live in `crates/docket-platform/src/herdr.rs`, and the declaration path comes from the contract JSON. `crates/docket-platform/tests/boundary.rs` is unchanged. The existing request state machine still handles start, failure, and retry. No open findings.
- **Spec.** The card tests and the six image pairs cover the approved design. The running window keeps its startup declaration, and the more specific launcher override cannot borrow the default launcher's support. No open findings. Remote machine chat uses its existing remote flow, which is outside this local declaration change.
- **Risk.** An unsupported window can offer live focus without falling back to launch. The interaction test verified that losing the live chat did not add another launcher call. The CLI tests verified that both declaration shapes work and that unknown keys still warn. Real Skills installation and native macOS rendering were not exercised. The Skills installer change remains separate.

## Commits and final gate

- `54b6bfd1cf6fe83dd0d3ece3a827483516ca6df8` Hide unavailable issue chat actions.
- `fb113c28678c6797f01659f24104ad9dfa4a717c` Resolve issue chat launchers at the platform boundary.

The first full gate, `t6nk`, failed at `platform_names_stay_in_platform` on `54b6bfd1` ([log](gate-fail-1.log)). The final run, `t6p8`, exited 0 on `fb113c28` after the fix. The [gate receipt](gates.json) pins that HEAD and the cached `origin/main` base. The worktree is clean.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.11 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-1ph.11: ok
gates feat/docket-1ph.11-chat-support: ok
```

No interactive test sessions were needed or started. No work remains in this build.
