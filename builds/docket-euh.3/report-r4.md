# Row-menu recapture after #661

Captured: 0f2ebb393cf44131e00dd5699196ead12af3e1aa f3239e63867c0c837afcb3046160007362e47294

The merge itself was clean. The first gate found that #661's new shared-controls check rejected the row-menu trigger and menu-item role in `menu/row.rs`. The follow-up commit moves that rendering into `kit.rs` without changing the menu handlers. All 16 PNGs are byte-identical to the first merged capture, so the follow-up adds no visible changes. Nothing was pushed.

## What changed in the pictures

Compared each new PNG with its previous version. All 16 differ, but the changes are confined to the Backlog pane and the Review desk header. The Review desk body and the rest of the window are pixel-identical to the previous capture on each side.

| Pictures | Difference from the previous round | Source |
| --- | --- | --- |
| All eight pairs | **History** changes from a boxed key to a text link with a trailing chevron. The adjacent queue selector moves to the right. | #661's shared navigation link in `view/needs_you/chrome.rs`. |
| `row-keys`, `backlog-kept`, `proposal-refusal`, `work-new`, `close-confirm` | Backlog group titles have leading disclosure chevrons instead of **Hide tickets** keys. Titles, counts, and summaries move right to clear the chevron. The shorter headers pull the rows up, along with the open Backlog menus and the inline close confirmation where shown. More of the lower rows fits in the window. **Bring back epic** stays separate at the right of its header. | #661's heading disclosure in `backlog/groups.rs`. |
| `backlog-new`, `work-awaiting`, `work-approved` | The same shorter headers change which content is visible near the top of the bottom-scrolled Backlog. The lower rows remain anchored near the bottom. The Work menus do not move. | The Backlog header change in #661. The scroll reaches the end of a shorter list. |

I replaced all eight pairs under the existing filenames and kept the [manifest](evidence/manifest.json) unchanged. Both sides use normal `dev` builds, the same private Sway session at 1600 × 1000, the same light theme, and the same synthetic Harbor fixture and offline Herdr and forge stubs. The fixture has no forge remote.

## Checks

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the follow-up, with 1,273 window tests and 116 script tests passing. The window tests cover the row-menu keyboard and build-lock behavior, disclosure keyboard behavior, and Results link alignment and return to queue.
- In the merged window, clicking the Ferry timetable heading folded its rows and Enter reopened them. The reopened row menu copied `harbor-1.1` with Down and Enter. History opened and **Open decisions** returned to the queue. **Move to Backlog** opened the reason form from the Work menu.
- The old **Close epic** key and the new menu item both opened the same confirmation. I canceled both without closing the epic. I did not test against a live Herdr or forge. The scratch windows and Sway session were stopped.
- `docket check` passed in the worktree and main checkout, with warnings on unrelated tickets.
