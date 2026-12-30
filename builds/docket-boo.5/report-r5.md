# Home recapture after Do first and Status column

Captured: 461a96e40432d4f7cdd5ff3826fde0d6f8152b8a 3327b83c309d52ff4bd92e121107ba3ae67c4073

The Do first merge kept both sets of shared `kit.rs` exports. The Status column merge needed no conflict resolution. A fresh fetch confirmed that the captured base was still `origin/main`. Nothing was pushed.

## Picture differences

Recaptured all seven [manifest pairs](evidence/r5/manifest.json) and eight supplemental pairs with the original filenames. Both sides used normal `cargo build --locked -p docket-cli` binaries, the previous window sizes and themes, and copies of the same Atlas, Inkwell, and Voyager fixture. The private Sway runs used the same isolated Herdr and forge stubs and checked the window's source SHA.

Compared every image with [round 4](evidence/r5/pixel-comparison.txt) and [round 3](evidence/r5/pixel-comparison-r3.txt). The Status column merge, #664, changes Board's ticket grouping and reasons and renames the shared footer chip from `1 stalled` to `1 stuck`. At narrower widths the shorter label also shifts adjacent footer controls. No Home content changed.

| Pair | Board change | Home change |
| --- | --- | --- |
| Lane order, start order, blocked causes | Same busy Board image. Approval and question cards move to Blocked, the Slot wait column disappears into Ready, and `atl-104` moves to Coordinator handoff. Reasons include `Waiting for atl-108`, `Not in line yet`, and `Build failed`. The footer says `1 stuck`. | Footer label only. The expanded causes stay open in the blocked-causes image. |
| Card detail | Footer label and one animated Building icon frame in the Atlas summary. | Footer label only. |
| Responsive lanes, narrow | The busy Board changes appear at 1130 and 700 px, with different line wraps and fewer lower cards in view. | Footer label and footer reflow only. |
| Empty lanes | Both cards move from Ready to Blocked. The reasons are `Needs your approval` and `Wait for the road closure report`. | Pixel-identical. |
| Read states, Herdr unavailable | Board shows the new Blocked reasons and Coordinator handoff. The Ready column shows claimed cards as `Starting` instead of placing them in Building while Herdr is unread. | Pixel-identical. |
| Dark, tall, forge unavailable, project unreadable | The same busy Board changes apply to each variant. The tall view also shows the approved Inkwell pull under Stalled. | Footer label only. |
| Clear | The lone card moves from Ready to Blocked with `Needs your approval`. | Pixel-identical. |
| No tickets | Pixel-identical. | Pixel-identical. |

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final merge. It passed Home's keyboard disclosure test and the shared-control guard. One macOS-only script test skipped on Linux. See the [gate log](evidence/r5/gate.log) and [capture log](evidence/r5/capture.log). No private Sway process or window remains. The built-in offscreen `docket ui shot` was not retested.

To try the merged build, run `docket ui send home` in its window. Tab to `Show N more` and press Enter to expand the lane. Run `docket ui send board` to return to Board and restore its selected tab.
