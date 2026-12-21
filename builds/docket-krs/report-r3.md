# docket-krs: Resend notice, integration refresh

## Summary

Tickets: docket-krs

Design: docket-krs docket-q-c82ee7f1829b9a85 f9f97ab0d50415a09565bfe3ffebfb988f5bc7b82ec6b7d485d1f54ad5f2d778 Resend notice

Visual change: docket-krs/pr-card-wide-dark: The approved card shows the capped notice and Resend notice under its status.
Visual change: docket-krs/pr-card-narrow-light: The same warning and control fit side by side at narrow width.

The pull request still shows **Approved on Local** when notification reaches the retry cap. **Resend notice** tries delivery once for the current approved head. Confirmation clears the warning without writing another approval or resetting the automatic retry budget.

## Merge commits and conflicts

`1b1a5ba2eb429699ec2181d17dc2a73f5ebf1a22` merged cached tip `28856c2b9b465fa353fcc70967f96dc64131ffdf` into PR #469's branch. Two conflicts:

| File | Resolution |
| --- | --- |
| `crates/docket-window/src/pulls/view.rs` | Kept the capped-notice row after pull metadata. Preserved integration's `State::Release` guard around check lines. |
| `crates/docket-window/src/pulls/view/actions.rs` | Kept integration's Approved on Local hit marker and carried-approval note. For ordinary approvals, kept suppression of the delivery receipt while the warning is visible and restored the delivered receipt after a confirmed resend. |

`e8c7b1fc1617c5b800e5384021a62f0cef6fe2f3` then merged cached tip `5ee53984cd9ed73f99097125717a324c31678642` without conflicts. The feature's source patch stayed the same. Closeout later merged `ee9052dd` at `b428774d` and added the publication documents at `7568f833`. I then merged the latest cached tip, `ebe4d3b2`, at `b080742479ca206c4063617899a592ea945512e9` without conflicts. `git diff --check` and formatting passed. The base moved during publish, so I merged pinned tip `b6c30477` at `b6cd1d2fe82c0592a212c5522fa6a502687d9307`, again without conflicts. Formatting and `git diff --check` passed, and the feature's source patch ID stayed the same. I did not push or change ticket status.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 b6cd1d2fe82c0592a212c5522fa6a502687d9307

[Native capture manifest](evidence/manifest.json): 1198×720 dark and 658×720 light in private headless Sway. The before binary came from a Git archive of `b6c30477`; I rebuilt the after binary at `b6cd1d2f`. Both used `cargo build -p docket-cli --locked` in separate target directories. The captures used made-up PR #7 and local GitHub and Herdr fixtures.

- In each layout, I clicked **Resend notice**. The fixture saw one paste. The capped record cleared, and the saved approval receipt stayed byte-for-byte unchanged.
- The restored card matched the before card pixel-for-pixel in both layouts. The only frame differences were the elapsed-read text and the wide Board spinner, both outside the card.
- On `e8c7b1fc`, the workspace test run in `gate-fail-3.log` passed all three `approval_retry` tests and the carried-approval, open-blocker and release-row tests. It passed 979 window tests in all. The failure was in a later Python step, not in the Rust suite.
- The ticket checkout's `docket check` returned `valid: true`, no errors, and 15 tracker warnings. No scratch window remains.

## Review notes

Reviewed the three-dot diff from the brief's base `e13c246c978a0b66b9be9b1e702f17956dfa0367`, separating the inherited integration changes from the feature patch against `5ee53984`.

- **Standards:** No open findings. The resolutions retain the existing view helpers and resend state machine. `git diff --check` is clean against both refs. I did not re-review the unrelated integration PRs as new feature work.
- **Spec:** No open findings. Native captures show the approved design at both widths. The warning and button sit together below status, distinct from the green approval receipt. The window tests verify that carry, blocker, release, and stale-head behavior survive. The merge did not change retry timing, cap, wording, routing, or approval authority. I did not assess unrelated screens.
- **Risk:** No open Critical or Important findings in scope. The resend still checks the exact capped record, the current head, and the saved approval under the per-pull attempt lock. The lock-contention and stale-head tests exercise those guards; the running app confirmed one paste without republishing the approval. There is no format change. A paste that arrived without confirmation may still be repeated by an explicit resend. Live GitHub and Herdr delivery, mixed-version windows, and keyboard-only interaction were not exercised.

## Gates

Publication closeout recorded exit 0 at `14664c1da15ca721a9b94983c98d7c23115340fe` against `ebe4d3b2` for `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Publish stopped because the integration tip moved during that run. Per the coordinator, closeout will run the gate again for the new publication head.

The earlier build closeout ran from `~/dev/utils/docket` with `timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-krs --gate-timeout 5400`. Its exact `--gate` command was:

```sh
nice -n 19 env -u HC_TERMINAL_SOCKET -u HC_SCOPE -u HC_TERMINAL_ID -u HC_SESSION CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 HOME=~/dev/utils/docket-krs/.pi/krs/r3/home CARGO_HOME=~/.cargo RUSTUP_HOME=~/.rustup MISE_DATA_DIR=~/.local/share/mise PATH=~/.cargo/bin:/usr/bin:/bin XDG_RUNTIME_DIR=~/dev/utils/docket-krs/.pi/krs/r3/runtime HC_SOCKET=~/dev/utils/docket-krs/.pi/krs/r3/runtime/herdr.sock scripts/gate.sh
```

Terminal `t564` exited 0 at `e8c7b1fc1617c5b800e5384021a62f0cef6fe2f3`:

```text
check_gate docket-krs: ok
gates feat/docket-krs-resend-notice: ok
```

The first two runs exposed an isolation setup problem. The refusing `hc` stub looked installed to Python's live exec test. Isolating the outer wrapper also hid its Herdr address from the receipt recorder. The passing run isolates only `scripts/gate.sh`, uses a scratch home and socket, and has no `hc` executable on its `PATH`. `LiveHcExecTests.test_local_exec_stdio_contract` takes its built-in skip in that environment, as confirmed by the focused Python check. No source or gate policy changes were needed.

No known build work remains. The worktree is clean. No child test agents were started. Command terminals `t54w`, `t550`, `t554`, `t55n`, `t55v`, `t561`, `t564`, `t56g`, `t56r`, `t570`, `t57w`, `t584`, and `t5bc` exited.

## Try it

This is a native app. There is no preview unit, URL, database, browser walkthrough, or video. While the worktree is available, replay the before and after captures on private headless Sway:

```sh
cd ~/dev/utils/docket-krs
OUT=$(mktemp -d)
python3 .pi/krs/capture.py before .pi/krs/r3/docket-before-b6c30477 "$OUT" --click .pi/krs/click
python3 .pi/krs/capture.py after .pi/krs/r3/docket-after-b6cd1d2f "$OUT" --click .pi/krs/click
printf '%s\n' "$OUT"
```

Open `before.png`, `after.png`, and `after-restored.png` in either `pr-card-*` folder. Only `after.png` shows the warning and Resend notice. All three retain the green Approved on Local status.
