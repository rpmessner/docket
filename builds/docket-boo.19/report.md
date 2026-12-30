# Confirm appears where Close epic was

Captured: a363939e707d7530ed7be5bd960c0ed073130363 ec3f04bf914fcf990e212667c65abc02f9732153

Design: Specified: the owner described the look

On Graph’s Finished row, Confirm takes the top and right edge of Close epic. Cancel sits to its left, and the question replaces the count. The wording and confirmation step are unchanged. Home still opens the confirmation from its existing menu.

**Try it:** On Graph → Epic map, filter to Finished and open an epic. Click Close epic. In a wide window the graph below the row stays still. Click Cancel to restore the row. In a narrow window the question wraps on the left and both buttons stay on the right. Tab to see focus on each button.

**Pictures:** [Wide before](evidence/wide-before.png) · [Wide after](evidence/wide-after.png) · [Narrow before](evidence/narrow-before.png) · [Narrow after](evidence/narrow-after.png). Normal dev builds in private Sway, with the same fictional repo, theme, and stub services. The wide graph below the row was pixel-identical, and clicking Cancel restored the row pixel for pixel. Tab reached both buttons at both widths. The confirmation fits in [Home’s menu flow](evidence/extra/after-home-menu.png) and the [compact map tile](evidence/extra/after-map-tile.png). The unrelated issue-chat notice clips at 410 px on both builds. No scratch window remains.

**Checks:** The new window regression failed on the old layout and passed on the fix. At the merged head, formatting passed; `scripts/gate.sh` stopped at Rust 1.101 Clippy. The seven lint errors and one warning match clean `a363939e` at the same locations. The remaining checks passed separately: no-desktop build, 2,802 Rust tests, dependency policy, lint floor, text guard, 116 script tests, and 36 Mac script checks (one skipped). `docket check` reported no errors. The branch is committed and not pushed.
