## Summary

Tickets: docket-v2q.5

Design: Specified: the owner described the look

On another machine's tab, design questions, steps and pull requests now show pictures the way Local does, so you can pick a design from my_mac.

```text
far card            before                      after
design question     list of image links         Local's grid, Pick buttons, viewer, compare
step / pull         links                       pictures inline with captions
picture fetch       -                           far docket serves only images attached to that
                                                exact question or step version; stale replies dropped
pick                -                           existing reviewed answer (Args::Pick) on the far machine
```

Visual change: docket-v2q.5/grid-658: design picker at 658 px: Local's Before/After grid with Pick buttons, not image links
Visual change: docket-v2q.5/grid-1198: design picker at 1198 px beside the board, same grid as Local
Visual change: docket-v2q.5/step: step pictures and caption inline, as on Local
Visual change: docket-v2q.5/pull: pull request description pictures inline, as on Local
Visual change: docket-v2q.5/viewer: picture viewer opens in the decision pane, far strip kept
Visual change: docket-v2q.5/compare-658: compare view, Before above After in the decision pane
Visual change: docket-v2q.5/compare-1198: compare view, Before and After side by side across both panes
Visual change: docket-v2q.5/failed: a picture that fails to load shows Local's placeholder and Retry; picks wait for it

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 c7b25098feb27ba8a8613d4455ffb110fbbcc309

- Offscreen captures with made-up machines and projects at 658 and 1198; each row's first extra is the same card on Local.
- Two CLI tests on scratch checkouts: the far side returns only attached, current pictures and refuses other files and stale versions.
- Window tests: picker, viewer, compare and failed-load states; a late reply for an old version is ignored.
- `scripts/gate.sh` exited 0.
- Not verified: on my_mac against the real desktop; the check is picking an option on a design question from my_mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** far decision cards

🤖 Generated with [Claude Code](https://claude.com/claude-code)
