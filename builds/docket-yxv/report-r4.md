# docket-yxv round 4: captures at the current base and head

Design: docket-yxv docket-q-0b610fb5d632ec0c 3462c00aa35c089a4c1211789d31ae469d4dfd7dc51baa4989cb59f03cc12619 A: lines spread, arrivals join (mockup)

## What changed
- Recaptured all 16 pictures in `~/dev/utils/docket/builds/docket-yxv/evidence/`: before from `951833cb` (a fresh build outside the worktree), after from `d746f900` (rebuilt from the branch head). Same window sizes (1600x900 wide, 800x900 narrow), themes, scratch data and crop boxes as round 3; the boxes came out identical. Basenames and `manifest.json` unchanged.
- No code change and no commit this round, so no gate rerun. The head `d746f900` is the one that passed the gate in round 2.

## Captures
Captured: 951833cb86e0ddf191b62247a938570a019fd1c2 d746f9008a0474e3f632ea6a09ccbd3c8217258f

The data is a scratch copy of docket's tickets with docket-nwi.11 reopened and docket-nwi.22 closed, so the window opens on the busy ticket and its eight lines show as open (solid) blockers; nothing else is changed. Before and after use the same window, theme and data.

## Review notes
- `951833cb` reached from this shell (no fetch needed). Its diff from `72d3ad76` is tickets and a research note only, so the before pictures show the same drawing as in round 3.
- Compared the before and after pictures of nwi wide dark: they differ (md5), and the crop boxes match round 3's. I did not reopen the other 15 at full size.
- My private Sway, window and the before worktree are stopped and removed.
