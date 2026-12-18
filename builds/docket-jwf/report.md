# Report: docket-jwf

## Summary
Right-clicking inside the top 30px of a question's answer box opened the card's evidence menu, not the field menu. Cause: the editor's paint canvas (the spot used for menu hit-testing and for the input handler) was `absolute().size_full()` with no inset. It sat at its static position (after the padding and text), about 8px right and 29px down of the field. Its top portion missed the box's top edge, so the click fell through to the card.

Fix: `inset_0()` on that canvas (crates/docket-window/src/editor.rs). Every editor renders through `Editor::render`, so the fix applies to all of them. The field carries a test-only `editor field` target. A regression test right-clicks 2px inside the field's top and bottom edges for the answer box and the list search, and checks the card's evidence menu still opens outside the field.

Commits (feature branch, not pushed): `64c2bbdc fix(docket-jwf): anchor the editor's spot to its field`; merge `568321b1` of the integration tip `b092a32d` (PR 367). HEAD: `568321b1`.

## Evidence
- Real pointer, headless sway (HEADLESS-1, 1600x1000), scratch docket window, throwaway repo and question with evidence. Right-click at (1318, 479), 2px inside the drawn box top (box spans y 477-528):
  - base cd47da01: `builds/docket-jwf/evidence/before-top-edge-base-cd47da01.png` shows "Open retention-notes.md" (bug).
  - merged fix: `builds/docket-jwf/evidence/after-top-edge-merged.png` shows Cut, Copy, Paste, Select All.
- Mechanism proof: with a test-only target on the field, the field was drawn at (1081,457) 476x50, the spot at (1089,486) 476x50, offset (+8,+29) = padding + text height. The same offset is in the real window (drawn box 477, spot 507).
- Harness: before the fix the new test fails ("menu Paste gone"); after, `menu` tests 33/33 pass.
- Controls: right-click on the card title still opens the evidence menu; right-click inside the spot opens the field menu.
- Gate (closeout, locked): `check_gate docket-jwf: ok`, `gates fix/docket-jwf-field-menu: ok`, at HEAD 568321b1. Gate command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, run from ~/dev/utils/docket (closeout refuses elsewhere); it ran in the worktree.

## Other editors
All editors (answer box, list search, filters, chat, step answers, machine forms) use `Editor::render`, so they share the offset and the fix. The new test exercises the answer box and the list search. Chat, step, and filter editors were not exercised individually in a window.

## Review notes
- Standards: one-line fix in the shared render; test hook is `cfg(test)`-only through `hit!`; no `#[allow]`, no lint changes.
- Spec: the regression test fails on base and passes on the fix; the menu suite passes. The Mac check (work_mac) is not run here; the window-seam result is Linux/headless only.
- Risk: no persistence, wire, public API, or config change. The input handler's bounds come from the same canvas, so IME candidate placement moves to the drawn field too (the intended behaviour). Visual output unchanged apart from the right-click target.
- Open: none for the fix. Not verified: Mac two-finger/Ctrl-click on the real device (the GPUI macOS layer maps Ctrl+left to right, so the path is the same).

## Try it
- Unit: crates/docket-window. Preview: none (no web app). Scratch window used a headless sway (HEADLESS-1), throwaway repo /tmp/djwf/repo, owner config/XDG untouched.
- To check by hand: right-click the top edge of the "Or write an answer" box on a question card; the Cut/Copy/Paste/Select All menu should open.
- Walkthrough JSON / recording: not produced (no browser or devserve app; visual evidence is the PNGs above).

## Process notes (disclosures)
- Earlier, a right-click at (2102, 515) on the shared desktop workspace 11 may have hit the owner's Chrome/Teams window. No visible menu followed. I did not touch the desktop again.
- Before the headless sway, I used a test-only wlr-virtual-pointer client (/tmp/djwf/vptr/vptr) because `swaymsg cursor press` delivers no button events with `WLR_LIBINPUT_NO_DEVICES=1` (seat capabilities 0). It only sends events into the headless compositor.
- Killed: headless sway (started by me, `/tmp/djwf/sway-run`) and my scratch docket window (pid 797348 at kill time). Verified: no sway or scratch docket process remains. The owner's `docket ui` (pid 466915, workspace 11) is untouched.
- Debug instrumentation used for diagnosis was reverted; its diff is in builds/docket-jwf/evidence/debug-spot-instrumentation.diff.

## Remaining work
- None for the fix. Coordinator: the commit is ready for review; nothing was pushed or merged.
