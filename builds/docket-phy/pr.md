## Summary

In a narrow window the first ticket now starts in the top third, empty Board lanes take no column, and the coordinator is stated once, in the footer, with one action. From the outside design critique (points 7 and 8), re-checked against fresh captures first.

This branch is built on the one-number branch (pull request 158) with the dead-coordinator branch (156) merged in, both on park-project (145). **Approve 145, 156 and 158 first**; until they merge, the diff here also shows their changes.

```diff
 first card, window 658 x 689
-  starts at y 275 (39.9% down)
+  starts at y 225 (32.7% down)        1198 wide: 227 -> 177

 Board
-  an empty lane keeps a column holding a dash; cards share a third of the width
+  a lane that is empty across the board takes no column; its "(0)" stays in the legend
   the repeated "Board" heading was already gone on the focused view; removed on grouped boards too

 coordinator
-  top bar: "Global coordinator ended [Resume] [Start a new one]"   and   footer: "No coordinator ... [Start coordinator]"
+  footer only: one sentence and one button, for the scope you are looking at
```

| What you are looking at | Footer says | Button |
| --- | --- | --- |
| Project, none running | No coordinator is running for the project | Start coordinator |
| Project, its own coordinator | its name (click focuses it) | Focus, beside a warning |
| Project, ended | how long ago | Resume coordinator |
| Project, covered by the global coordinator | which address covers it | Start coordinator locally |
| Covered, with a dead labelled terminal | the same, plus which terminal to unlabel | Start coordinator locally |
| Parked project | parked | none |
| All projects | the global coordinator: missing, present or ended | Start, Focus or Resume |

The table is in the spec (decision 43). Choosing between several candidates stays on the Go tab; a fresh start in place of Resume is done from the launcher, not a second button.

## Try it

After the coordinator installs this: narrow the window to about a third of the screen and open **Board**: cards span the full width and start just under the legend. Look at the footer: one coordinator sentence and at most one button. Choose **All projects** in the picker: the footer switches to the global coordinator.

## Evidence

- Rendered test failed first (first card at y 275, card 198 px wide) and passes now at both widths; also checks zero counts stay in the legend and that the global Resume no longer shows beside a project's Start.
- Each row of the table has a rendered test with a stand-in Herdr, including the exact launcher arguments.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip (run by the build; nothing has merged since).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before narrow](https://github.com/rpmessner/docket/blob/c721f6610e76c989760807ad3279e36f90c59fe6/docket-phy/before-658.png?raw=true) three coordinator buttons; card in a third of the width | ![after narrow](https://github.com/rpmessner/docket/blob/c721f6610e76c989760807ad3279e36f90c59fe6/docket-phy/after-658.png?raw=true) one line, one button; card full width |
| ![before wide](https://github.com/rpmessner/docket/blob/c721f6610e76c989760807ad3279e36f90c59fe6/docket-phy/before-1198.png?raw=true) | ![after wide](https://github.com/rpmessner/docket/blob/c721f6610e76c989760807ad3279e36f90c59fe6/docket-phy/after-1198.png?raw=true) |
| new | ![dead label](https://github.com/rpmessner/docket/blob/c721f6610e76c989760807ad3279e36f90c59fe6/docket-phy/after-dead-label.png?raw=true) covered, with the dead-terminal warning |

- Since your first approval: merged the current integration tip, and fixed a compile error on that tip (the park edit returned nothing where the build-limit change now expects "changed or not"; one line in `coordinator/parking.rs`). The tip does not build until this or its sibling pull request merges. Gate exits 0 at this head.

**Not verified:**
- While you look at one project, an ended global coordinator is no longer announced in the top bar; you see it under **All projects**, or as "covered" turning into "none running" for that project. If you want the global state always visible, say so on this pull request.
- "Top third" is met by a narrow margin at 658 (32.7%).
- No real coordinator was started or resumed in testing.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The Board layout and where the coordinator controls live change for every project.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
