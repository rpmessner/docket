## Summary

The kanban board, built on the saved ticket columns from #693. Every ticket is one card in one column, and moving a card by dragging or by keyboard saves its column. Backlog and Done fold to strips, each long column scrolls on its own, and the Review desk opens over the board. List and Graph show the same saved columns.

```text
Board (DOCKET_SAVED_BOARD=1; old pages stay the default)
  [Backlog strip] Ready | In progress | Review | Blocked [Done strip]
  card: title · stage or time · ticket number (never truncated)
        Blocked: Waits for "<blocker>"  or  You: <owner action>
  move: drag, or Space → ←/→ → Enter
        → Ticket::column_move()           # same write for both
        → column::permits_actor()         # Backlog → Ready: owner only, for now
  needs-you → Review desk over the board
List, Graph → the same Ticket::column() values
```

It's off by default. The old Home, Triage and Backlog pages and all their tests are unchanged. On real tickets nothing has a saved column yet, so all 761 would sit in Backlog. How the board replaces the old pages is the open question docket-q-bd920aa247767c90; the per-project switch itself is docket-uba.5. Build starts and close-out are unchanged (docket-uba.3, docket-uba.4).

Tickets: docket-uba.2
Design: Specified: the owner described the look
Visual change: docket-uba.2/board-972: one board with Ready, In progress, Review and Blocked side by side at 972 x 595, Backlog and Done folded, no page scroll
Visual change: docket-uba.2/board-1642: the same board at 1642 x 685

## Try it

From the build worktree, start the scratch fixture with the board on, using the command in `builds/docket-uba.2/report.md`. Open Backlog and drag **Check mooring 13 signage** to Ready. Then focus a card, press Space, choose with the arrow keys, and press Enter. Click **1 needs you** to open the Review desk over the board.

## Evidence

Normal-profile builds, private Sway, a made-up Harbor fixture, same data on both sides.

Captured: 4ba15c4b760907c96a8de41d8c47378d03fa20d6 d8c4c46a562a32bcca705c261067f110d05fe58e

| Change | Before | After |
| --- | --- | --- |
| docket-uba.2/board-972 | ![before](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/board-972/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/board-972/build-after.png?raw=true) |
| docket-uba.2/board-1642 | ![before](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/board-1642/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/board-1642/build-after.png?raw=true) |

Other states at 972 x 595: drag in progress ![drag](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-drag-972.png?raw=true) and saved ![drag saved](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-drag-saved-972.png?raw=true); keyboard move ![keyboard](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-keyboard-972.png?raw=true) and saved ![keyboard saved](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-keyboard-saved-972.png?raw=true); Review desk over the board ![desk](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-review-desk-972.png?raw=true); List ![list](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-list-972.png?raw=true) and Graph ![graph](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/extras/build-graph-972.png?raw=true) on the same columns.

- Replayed pointer drags and key presses both saved Ready. `docket ticket-state --json` confirmed harbor-11 and harbor-12, and Graph showed both as Ready.
- Five board tests pass: no layout shift, columns scroll on their own, List, Graph and reader agree, and keyboard key-down and key-up are handled.
- Workspace tests pass apart from main's known `owner_unfixable_picture_offers_send_back`, which fails the same way on 4ba15c4b.
- Clippy shows only main's eight known Rust 1.101 findings, which docket-cc1 fixes. Formatting, cargo-deny, lint floor, text guard, 116 Python tests and `docket check` pass.

Known, not changed here: with the board on, List and Graph still use the old project badge counts, which can include Go. The board's needs-you count leaves Go out.

## Merge Danger

**Door:** two-way. The board is off unless `DOCKET_SAVED_BOARD=1` is set.

**Blast Radius:** small while off. With it on, moving a card writes `tickets/<id>.column.json`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
