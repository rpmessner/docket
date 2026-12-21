# Review all ten changes in a pull request

**View 10 changes** opens a scrolling list of named Before and After pairs. **Open comparison** opens both pictures at full viewer size. Esc returns to the same row and restores focus, so Enter reopens that comparison. **Find change** jumps to a row without filtering the evidence. Ordinary PRs without named pairs keep their individual-picture viewer.

Docket now checks a 64 KiB UTF-8 body limit before parsing PR evidence, rather than refusing a seventeenth picture. The limit for pictured design questions stays at 16. Publication still requires the approved keys, matching capture refs, and distinct pinned pictures. The window rechecks every required side under the approval locks. The list keeps decoded pictures for the visible rows or the open comparison, not for the whole body.

## Verification

- The unchanged 6,333-byte [Fitted cards PR body](../docket-xg4.35/pr.md) passed `docket pull check-body` on the built CLI: `{"version":1,"complete":true,"gaps":[]}`. The integration-tip CLI rejected that body at 16 pictures. Deleting the tenth After made the new CLI name that missing side. Adding enough multibyte text made the new CLI report the size limit rather than accept the valid prefix.
- The 20-picture core test failed on the old count and prefix cutoffs, then passed. The focused `design_review` run passed all 15 tests. A separate case puts 20 unrelated pictures before the required pairs so a prefix cutoff cannot pass unnoticed.
- The window regression scrolls to change 10, opens both sides, and reopens the same comparison with Enter after Esc. The same test logs all 20 reads during locked approval, corrupts only the last After, and confirms that no receipt is written. The linked-repo test passed after updating its old loaded-picture count assertion to the stable change total. The prior gate failed on that assertion alone.
- In private headless Sway, native pointer and keyboard input reached the last comparison, returned to the same scroll position, and reopened both the row and the PR card with Enter. Find jumped to the requested change. A partial fixture showed the failed After on row 9 and a loading After on row 10. Retry recovered row 9 without removing either Before. A warm-cache approval against the fake forge wrote the scratch receipt in 0.79 s from scripted click to detection. Live GitHub latency was not measured.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 6b17b910894e35f55ce2c56bfb7ed80e1676c7aa

All captures use the same made-up Relay PR and a private Sway session. The Before binary is `b6c30477`, the current integration tip. The After binary is `6b17b910`. The five approved keys have matched `before.png` and `after.png` files:

| Change key | Evidence |
| --- | --- |
| `card-1198-dark` | [Wide card](evidence/native/card-1198-dark/) |
| `card-658-light` | [Narrow card](evidence/native/card-658-light/) |
| `viewer-1198-dark` | [Start of the list](evidence/native/viewer-1198-dark/) |
| `viewer-658-light` | [End of the list](evidence/native/viewer-658-light/) |
| `partial-658-light` | [Failure and loading](evidence/native/partial-658-light/). The Before ends at picture 16, so neither affected side is reachable. |

[All native captures](evidence/native/) also includes both full-size comparisons, the returned rows, the Find jump, and the recovered picture. All 16 PNGs have the named width and are 980 px tall.

### Differs from the pictures

The current window keeps its project chrome and narrow Tickets and Decisions tabs. The old window shows 16 individual pictures for this named table, not eight navigable pairs as the mockup assumed. At 658 px, the range can include the previous row's bottom gutter, so the capture reads “Showing 7–10” while the three complete rows are 8–10. The range could exclude padding-only intersections. No picture or title is hidden. The existing fit viewer puts its labels at the top of the canvas and stacks the full-size pair at 658 px.

## Review notes

- **Standards.** Reviewed against `ee9052dd` and separated the integration merges from this ticket's changes. The list and picture lifecycle each declare a transition table. The native drill found a focus issue: GPUI reclaimed focus before the virtual row was painted. Deferring focus to the painted row fixed it. The regression went red on Enter before the fix and passed afterward. No open Critical or Important findings.
- **Spec and UX.** The card count stays stable through failures. The three complete rows fit on the narrow capture after reducing their height. The shared card boundary keeps each pair together (law of common region), and the Retry button sits beside the failed side rather than competing with the row's comparison button (law of proximity). The gutter count above is a minor difference. The separate paired-machine reader retains its existing preload policy.
- **Risk.** The approval safeguard is the same locked recheck of the exact body, refs, and reviewed captures, including the final After. The corrupt-image test runs that path and fails if it writes a receipt. Per-image byte and dimension limits are unchanged. The gallery drops decoded pictures as they leave the working set and rejects late results from a different request or PR head. No storage format changed. Live forge timing and the 2× native layout were not tested.

## Final gate

Product commits: `df169c96`, `a72c8e79`, and `5a1ad26c`. The clean merged head is `6b17b910894e35f55ce2c56bfb7ed80e1676c7aa` on `b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034`.

`closeout.py gate docket-xg4.38` ran in Herdr terminal `t5b0`. It exited 0 and printed `check_gate docket-xg4.38: ok` and `gates feat/docket-xg4.38-change-list: ok`. [Gate record](gates.json), in order:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 PATH="$HOME/.local/share/mise/installs/shfmt/3.14.1:$PATH" /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

`docket check` returned valid with no errors and 17 existing warnings. Native capture terminals `t5b2` and `t5b5` exited 0. No scratch window or child agent remains. Nothing was pushed or published. Use the built CLI for the Fitted cards close-out check; the old integration CLI still rejects the body.

## Try it

Once the build and Fitted cards PR are available, open **Pull requests** in Docket. Click **View 10 changes** on that PR, scroll to the last change, and open its comparison. At 658 px you should see the Before above the After. Press Esc, then Enter. The same comparison should reopen.

The scratch fixture can also regenerate the evidence from `.pi/xg438/capture.py` in the build worktree. This is a native window with a fake forge and no database, preview unit, URL, browser walkthrough, or recording. The capture script closes the private window after the run.
