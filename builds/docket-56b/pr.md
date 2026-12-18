## Summary

Tickets: docket-56b
Design: docket-56b docket-q-e9c565608e7e92c7 4064264861e30762b5ed5e914b1a63a4c4f1b67dc6c0fc93eb989d5aba5c3847 Full edit
Visual change: docket-56b/ready-dark-1198: right-click menu on an answer box (ready dark 1198).
Visual change: docket-56b/ready-light-1198: right-click menu on an answer box (ready light 1198).
Visual change: docket-56b/ready-dark-658: right-click menu on an answer box (ready dark 658).
Visual change: docket-56b/empty-dark-1198: right-click menu on an answer box (empty dark 1198).
Visual change: docket-56b/empty-light-658: right-click menu on an answer box (empty light 658).
Visual change: docket-56b/selected-dark-1198: right-click menu on an answer box (selected dark 1198).
Visual change: docket-56b/selected-light-658: right-click menu on an answer box (selected light 658).

Right-click in any text field opens Cut, Copy, Paste and Select All, each with its platform shortcut read from the existing key bindings. Rows that can't act are dimmed and skipped by the highlight and keyboard.

```text
right-click in an Editor (highest precedence over cards and read-only text)
  menu: Cut  Copy  Paste  ─  Select All
  enabled: Cut/Copy need a selection, Paste needs clipboard text, Select All needs text
  all rows disabled → OpenDisabled: stays open, refuses Move/Activate (in the menu machine)
  focus, caret and selection are kept; an unfocused editor is focused on action
```

Works in every editable field: answer box, step reason and result, Backlog park reason, List search, Answered search, the Add machine form, and remote machine answer boxes.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e f38b5c580386e3f9f2d1a4a014440cc984716b3d

Made-up data, 658 and 1198, dark and light: ready (clipboard and text), empty selection, and selected text.

- Real-render window tests: enabled and disabled rows, focus and caret kept, Paste at caret and over a selection, Cut and Copy, Select All, click-outside and Escape, Enter and Shift+F10, unfocused-editor Paste, Control vs Command hints, the Add machine form, remote machine editors (and silence outside them), and every editable field kind.
- Menu machine tests, including the all-disabled refusals.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** menus

Right-click on remote machine screens is now handled for editors only; elsewhere it stays quiet as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
