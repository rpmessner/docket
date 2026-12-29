# docket-c9s.9: Board and Graph build shortcuts

Board keeps card → local shortcut → next card, in both directions. On Graph, Tab leaves the batch approval preview through the existing toolbar, then reaches the local shortcut and the next existing control. Both panes keep the focus ring and show “Open build in Herdr” on one line. GPUI’s keyboard click now opens the build once per Enter without also opening the card. Pointer behavior, hover tooltips, and Work approvals are unchanged.

## Evidence

Captured: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 702dedd55b48903d10b32fc158e9e7d08283e23e

[Picture manifest](evidence/manifest.json) lists all six named before/after pairs at 1198 dark and 658 light. I captured them in private headless Sway with fictional Atlas tickets and a recording Herdr stub. The native replay exercised Board forward and reverse, Graph batch → toolbar → shortcut → next control and Shift+Tab back, and Enter on both panes. On the base, one Enter recorded two `do agent.focus --terminal t7` calls on both panes and widths. On HEAD, it recorded one in each of the four cases. The Board tooltip covers part of the Building header while focused, as in the approved pictures. No live Herdr terminal was focused. No scratch window remains.

| Input test | Base | HEAD |
| --- | --- | --- |
| `board_tabs_between_cards_via_the_local_build_shortcut` | Passed. The approved design preserves this order. | Passed at both widths, forward and reverse. |
| `graph_tabs_through_the_toolbar_after_dismissing_batch_preview` | Failed on the first Tab out of batch approval: focus skipped the toolbar in the split view. | Passed at both widths, including the epic ID copy stop and Shift+Tab from the next control. |
| `build_shortcut_focus_tooltip_is_one_line` | Failed: the split Board tooltip measured 286 px high. | Passed on both panes and widths. |
| `build_shortcut_enter_focuses_herdr_once` | Failed: two recorded calls for one Enter. The native replay reproduced this on both panes. | Passed on both panes without card selection. |

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::open_build` passed 6/6, including the existing pointer, stale shortcut, and remote card tests. `docket check` returned `valid: true` with no errors. `git diff --check` passed, and the worktree is clean.

## Final gate

Ran from the main checkout using the required command:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The first run rejected a test-only `unwrap_or_default` in Clippy ([log](gate-fail-1.log)). The second commit replaces it with an explicit assertion message. On final HEAD `702dedd55b48903d10b32fc158e9e7d08283e23e`, formatting and Clippy passed. The window suite recorded **1107 passed, 2 failed**. The only failures are the two on the pinned base documented in `docket-p9m.25`:

- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content`
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`

[Full gate log](gate-fail-2.log). Cargo exited 101, so the later gate steps did not run and there is no passing full-gate receipt. `docket-p9m.25` closed as merged while this branch was testing its pinned base. The coordinator can bring that fix into the branch and rerun the gate. I did not change the pull-card tests or push the branch.

## Review notes

- **Standards:** Fixed the Clippy finding above. The diff keeps the existing Open build state machine and uses GPUI tab groups instead of new focus state. No outstanding Critical or Important findings.
- **Spec:** The captured ring, Board order, one-line tooltip, and Graph order match the pick. Batch preview still hides shortcuts. The Graph node and remote location text do not gain stops. The native fixture and input tests passed; a live Herdr handoff was out of scope. No outstanding Critical or Important findings.
- **Risk:** No changes to persistence, wire formats, public APIs, shared config, or concurrency. Activation still uses the existing state machine and rechecks the terminal before focusing it.

Commits: `96abe1c8cf854ea63803f2e4d72ce97575ccbb92`, `702dedd55b48903d10b32fc158e9e7d08283e23e`.

No test agents or preview remain. Exited scratch terminals: `t7f6`, `t7fh`, `t7fq`, `t7ft`, `t7fw`, `t7g0`, `t7g2`, `t7g3`, `t7g6`, `t7gf`, `t7gg`, `t7gh`, `t7gj`, `t7gn`, `t7gp`, `t7gq`, `t7gt`, `t7hd`, `t7hg`, `t7hh`.

## Try it

This is a native window. There is no browser preview, URL, walkthrough JSON, or video. From the build worktree, run `python3 .pi/capture.py .pi/docket-head after` to replay the private Sway check. The script seeds and removes its scratch repo itself, records one focus call per pane and width, and writes PNGs to the manifest paths. To try it in an installed window, Tab from a Board card with a local build to its terminal icon, then Tab to the next card. Shift+Tab returns to the icon. On Graph, start at batch approval and Tab through the toolbar to the icon. On either pane, look for the one-line tooltip and press Enter once.
