# docket-dnc.37.16 — Select and copy static text

Branch `feat/docket-dnc.37.16-select-text`, base `ba3764c`, clean worktree. No push, PR or merge.

## Landed

- `19e4b1b` — ticket, committed first.
- `2e14c50` — shared GPUI element and selection table; reader, document and styled markdown text, platform clipboard and primary selection, navigation clearing.
- `84dd79e` — Board cards and project names, Go and Backlog rows, virtual List cells, notices and footer warning. The build indicator is still a button. Captures preserve the selection. Per coordinator, this slice went ahead while the owner guard was being fixed.
- `2cbc50b` — questions, answers on display, evidence, PR rows and descriptions. A press on question text defers engagement until release so a drag doesn't create a visit.
- `09bcada` — Board/List padding, reader headings and links, window-level release over the divider, rendered regression tests including edge scrolling.

## Selection table

| Event | From | To | Effect |
|---|---|---|---|
| Press | any | Pressed | Anchor on text; preserve normal click |
| Expand | any | Dragging | Word, paragraph, or Shift extension |
| Move beyond 4 px or continue drag | Pressed, Dragging | Dragging | Extend in originating pane |
| Release | Pressed | Idle | Reset, allow click |
| Release | Dragging | Selected | Set primary selection, suppress click |
| Clear | any | Idle | Reset |
| Move or release | Idle, Selected | refused | No press |

Ctrl+C reads the current plain selection. Theme `selection` maps to `Theme.border`. No history or record write for selection. Tests check `TABLE` against `step` and that only a drag release publishes primary.

## Try it

Run the branch binary `target/debug/docket ui` in a separate scratch session. Drag across a Board title, press Ctrl+C, paste into List search; the drag should not open the ticket. Click the same card to open it. In the reader, drag across paragraphs or past an edge, double-click a word, triple-click a paragraph, Shift+click to extend, Escape to clear. Double-click a dotted ticket id and copy it. Click a document link normally to follow it. Try the divider and mouse back/forward.

## Evidence and review

On the final build, launched an isolated headless Sway Wayland seat via Hyprland's workspace 15 silent rule, with its own workspace 15, runtime, config, state, scratch alpha repo, notifications off and no hc in PATH. Verified PID 1391699 and repo before input. Used a Wayland virtual pointer limited to that socket, `wtype` Ctrl+C and `wl-paste` both normal and primary. The card returned `Review the release notes`; the reader returned these two lines from a body containing bold markup:

```text
Copy the release summary from this ticket.
Include the date and the latest changes.
```

Ctrl+V into the real List search editor inserted both lines. 1198×720 captures: [card](evidence/sel-card.png), [reader](evidence/sel-reader.png), [paste](evidence/sel-paste.png). Both scratch runs closed; PIDs 1192581 and 1391699 and their compositors absent. Hyprland client runtime check found no remaining window of mine.

Reviewed against `ba3764c` for standards, spec and click regression risk. The rendered tests caught drags starting on card padding opening the card and releases over the occluding divider losing primary selection. Both fixed and retested. 194 window tests passed, including selection, history, divider and existing control tests. No lint/protected config changes. `docket check` valid; pre-existing stale Go mark warning on closed docket-b1n left alone.

Not independently verified: physical middle-button paste (verified the Wayland primary buffer instead), actual hardware on the owner's compositor, a live Backlog or footer-warning drag, very long virtual-list drags across many screens, or every possible markdown shape. No optional row-id shortcut. Keyboard selection of static text is out of scope.

## Gate

`scripts/gate.sh` exit 0 (`t14n`, `target/select-gate.log`):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (326 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.274s

OK
```
