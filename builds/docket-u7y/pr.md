## Summary

Tickets: docket-u7y

Design: docket-u7y docket-q-3ceb888f9523f48e f78751a4945a5de2ce84b802583ada5006e296d1430f66a7bc1c626f64eb39be Grid

Visual change: docket-u7y/card-658: narrow window: the card shows the shared Before and every option in columns, one row per change, Pick under each column.

Visual change: docket-u7y/card-1198: wide window, Decisions pane at its default width: the same grid with small pictures and change names above each row.

Visual change: docket-u7y/single-658: viewer, Single, narrow: the shared Before is one thumbnail beside the options instead of one copy per option.

Visual change: docket-u7y/single-1198: viewer, Single, wide: the same in the split pane.

Visual change: docket-u7y/paired-658: viewer, Paired, narrow: the Before stays put while you switch options.

Visual change: docket-u7y/paired-1198: viewer, Paired, wide: Before and After side by side across both panes.

Visual change: docket-u7y/missing-658: a change with no Before, narrow: a "No Before" box, "After only", and Paired unavailable for that change.

Visual change: docket-u7y/missing-1198: the same, wide.

A design question now shows its pictures as a grid: one row per change, one shared Before, and every option's After in its own column with Pick underneath. This builds your pick, "Grid". It fixes what you hit while picking: every option opening on an identical copied Before, and a pair that was two unrelated screens.

```diff
 design question card
-  one option at a time; each option carries its own copy of the Before
+  grid: Shared Before | After · A | After · B | After · C, one row per change, Pick under each column
+  more options than fit: "Options 1-3 of 4" with arrows; the Before column stays in place
+  a change with no Before: a "No Before" box, never a blank or a stand-in
 picture viewer
+  Single: the shared Before is one thumbnail next to the options
+  Paired: the Before stays while you switch options; unavailable when a change has no Before
 filing (for agents)
+  options name a "before" and an "after" per change; a Before is filed once
   old questions and the old list form     still open and still work
```

## Different from the picture you picked

The 1198 mockup was drawn with the Decisions pane at full width. The real window always splits at that width, so the pane is 420 to 650 wide. You saw real captures of the result and answered "Keep going" (docket-q-2598b6705ed97e3e): at the default pane width the pictures are small (about 84 wide) with change names above each row; wider panes and the narrow window get larger pictures with names at the left.

## Try it

After this is installed, the next design question I file for you uses the grid. Until the skills side is updated (sk-te6) I keep filing the old way, and those questions look as they do today.

## Evidence

Captured: 8af14f331e5d0d996fafffc884954f047e343ef6 decc05e5aebff7c92699d6a11fd48ee470223d7e

Offscreen renders of the built screens with made-up data (a harbour forecast with options Line, Bars and Area). "Before" is the same question filed the old way, with copied Befores.

| Change | Before | After |
| --- | --- | --- |
| docket-u7y/card-658 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/card-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/card-658/built-after.png?raw=true) |
| docket-u7y/card-1198 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/card-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/card-1198/built-after.png?raw=true) |
| docket-u7y/single-658 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/single-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/single-658/built-after.png?raw=true) |
| docket-u7y/single-1198 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/single-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/single-1198/built-after.png?raw=true) |
| docket-u7y/paired-658 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/paired-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/paired-658/built-after.png?raw=true) |
| docket-u7y/paired-1198 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/paired-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/paired-1198/built-after.png?raw=true) |
| docket-u7y/missing-658 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/missing-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/missing-658/built-after.png?raw=true) |
| docket-u7y/missing-1198 | ![before](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/missing-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/72a757a94b89fc227011adb543f0001bc50bdcbc/docket-u7y/missing-1198/built-after.png?raw=true) |

- Tests cover the shared Before in the stored proposal, old answered questions keeping their recorded hash, the card at both widths with three and four options, Pick for every column including the last, and the viewer in Single and Paired.
- Pick stays unavailable until every picture of the proposal has loaded, including pictures in columns that are scrolled out of view.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the brief, report and ticket record).

**Not verified:** not tried in your real window or against live GitHub pictures; only the dark palette was rendered. Whether a filed Before really is the same screen as its After is still up to whoever files it; the card can only check that each side is named.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Design questions and the picture viewer. Agents that read the stored options see a new shape for newly filed questions; old ones are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
