# docket-p9m.22 — tip merge

## What changed

Resolved the merge conflict in `crates/docket-window/src/pulls/view.rs` by keeping both module declarations: `header` from main and `ledger` from this branch. No other manual resolutions or product edits. Merge commit `31b16f2988da2ac5c2e4b91f7e8556421e463ef9` has parents `ee6161bb54b8b1710ceb20d89bcd4647aa60dbf5` and `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`, in that order. The worktree is clean. Nothing was pushed.

## Evidence

Captured: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 31b16f2988da2ac5c2e4b91f7e8556421e463ef9

- All four `input_tests::needs_you::open_pulls` tests failed as expected on the pinned main snapshot with only the test fixture backported: missing `Other target branches (1)` and the expected counts (`2 waiting · 4 open on GitHub`, `38 waiting · 40 open on GitHub`, and `2 waiting · 8 open on GitHub`). All four passed on the merged snapshot. The full focused command, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --lib --locked --offline input_tests::needs_you`, passed 26 tests. The final workspace run also passed all four new route tests.
- Recaptured in private headless Sway with the same fictional Atlas fixture at both revisions. `builds/docket-p9m.22/evidence/manifest.json` names `docket-p9m.22/list-1198-dark` and `docket-p9m.22/list-658-light`. The six files in the manifest byte-match the fresh captures. `magick compare -metric AE` found zero differing pixels against the previous round for every capture: dark before 1198×148, dark after 1198×432, light before 658×132, light after 658×424, long 658×840, and extra states 1198×796. I inspected the After images: waiting rows still lead, both group labels and buttons are intact, and `after-long.png` shows `38 waiting · 40 open on GitHub` before the groups scroll into view. No owner window was used; no fixture window or scratch Sway remains. Focused/build/gate terminals `t7bg`, `t7bh`, `t7bk`, and `t7br` exited. No test agents were launched.
- `docket check` in the main checkout returned `valid: true` with existing warnings. `git diff --check 7a422b75ccd0770afece2a6110f3cbfde73ea1b8...HEAD` passed. A raw first-parent staged diff check flagged trailing spaces in an incoming main build report (`builds/docket-gi0/report-r2.md:13`); left unchanged as it is not part of the ticket diff.

## Try it

In the updated native window, open **Review desk → Pull requests** for a project with an unrecorded or off-target open pull. Check the header counts it, the compact row shows the actual target and reason, and **Open on GitHub** points to the pull. Open a waiting row to check that Approve still appears in the reader. No browser preview, walkthrough, database, or video applies to this native round. The screenshot fixture is seeded by `crates/docket-window/src/pulls/tests/open_pulls.rs`; scratch capture helper is `.pi/r4/capture.py` in the build worktree.

## Review notes

- **Standards:** No open Critical or Important findings. Reviewed the branch changes against brief base `7db0b7b1` and isolated the ticket changes against merged main. The manual resolution keeps main's existing header renderer and the separate ledger module. No new transitions, lint exceptions, or protected edits.
- **Spec:** No open ticket-scope findings. Fresh pixels match the previous implementation. The route tests verify group order, both GitHub link destinations, no Approve or Record on the new cards, preserved Approve in the waiting reader, and the unchanged Needs you count. Did not use live forge data or test OS browser handoff or macOS.
- **Risk:** No ticket changes to approval preflight, persistence, wire format, public API, shared config, or concurrency. The full gate is blocked by the two main failures already assigned to `docket-p9m.25`. I reproduced each on the pinned main snapshot as well and did not change either test.

## Final gate — blocked on main

Tested HEAD `31b16f2988da2ac5c2e4b91f7e8556421e463ef9`. The ordered gate command list contains one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Invoked once in Herdr from the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.22 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`check_gate docket-p9m.22: ok`; format and Clippy passed. Workspace tests stopped the command (exit 101; wrapper exit 1). The window result was 1107 passed, 2 failed. The only failures were:

- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content`
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`

Log: `~/dev/utils/docket/builds/docket-p9m.22/gate-fail-2.log`. No passing gate record for this HEAD. Per the coordinator's instruction, the remaining work is to rerun after the main fixes, not to change those tests here.
