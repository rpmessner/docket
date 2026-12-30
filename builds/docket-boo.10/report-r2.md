Built option A in `e183c3d3`. Home and `docket ticket-state` show `Fix round 3 · 4 h` or `Building · 2 min` when the record supports it. On narrow Home cards, the ticket number gives way before the status line; hover still offers Copy number.

To try it, open Home with a fix round running, then open the review desk to narrow the card. Run `docket ticket-state` in the same project to compare. The [private Sway captures](evidence/manifest.json) match the approved Building lanes pixel for pixel at both widths. I copied `harbor-27` from a narrow card and verified a live stage reset, a counter-only round reset, and the clock continuing through another write in the same round. A cold read without timing evidence shows `Fix round 4` without an age in both Home and the command.

The command reproduced the stale four-hour age on main; the regression test and all 2,798 Rust tests passed on the branch. Formatting, the no-desktop build, dependency checks, lint floor, text guard, script tests and `docket check` passed. The gate stops at Clippy on Rust 1.101: all eight diagnostics reproduced on `69088bbd` with none in changed files. I ran the later gate steps separately. No scratch windows remain.

Existing UI bug: the Copy number tooltip crosses the Finishing up heading on [main `69088bbd`](evidence/status-before-copy-hover.png) and [this branch](evidence/status-after-copy-hover.png). All 5,890 pixels in the tooltip and overlap region match. No code changed for this follow-up.

Captured: 69088bbda9c4005cd53a089e72b4d5f15a94316f e183c3d395ce05177233c535122282463e81bb0d
