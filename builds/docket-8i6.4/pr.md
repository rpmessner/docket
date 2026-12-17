## Summary

Tickets: docket-8i6.4

Design: docket-8i6.4 docket-q-accc9f241bff8843 e03a9f634591e1062e51a3b272aa361761e9984d32a0378462e80c2d8185de2c Follows

The coordinator line follows the selected initiative (top-level epic), as the owner picked (Follows), and the Board, lanes and Work approvals show who covers each initiative.

```text
select an epic
  own coordinator live      -> "Coordinator: <initiative>"  [Focus]            chip: Own coordinator · Live
  own coordinator ended     -> repo covers it                [Resume coordinator] chip: Ended · Repo covers it
  none                      -> covered by the repo coordinator [Start]         chip: Covered by the repo coordinator
  two coordinators          -> recovery line, no ambiguous Focus              chip: Two coordinators · Repo covers it
  no live repo coordinator  -> chips drop the "repo covers it" claim (No coordinator / Ended / Two coordinators)
clear the selection         -> the repo coordinator's line, as today
```

Start and Resume call the skills launcher with `<repo> --scope <epic> --focus` (sk-e21); Focus pins `--expect` the live address. Names, never terminal addresses. Narrow panes keep the state word and colour and put the full label in the tooltip.

Visual change: docket-8i6.4/line-658: selected initiative with a live coordinator, Focus
Visual change: docket-8i6.4/line-1198: ended initiative, Resume coordinator, repo covers it
Visual change: docket-8i6.4/coverage-658: initiative with no coordinator, Start; coverage chips on Board
Visual change: docket-8i6.4/coverage-1198: two coordinators, recovery line

## Evidence

Also captured, not picked separately (same design, other widths and cases): live-1198, ended-658, start-1198, conflict-658, lanes-658 (chip beside lane headings), absent-658 (no live repo coordinator) and compact-480 (narrow pane); listed in the build's manifest-all.json.

Captured: ae26861516cef16de0510fc1a3493e22f52cee38 8cf64b3d344f38ca9cdcfcf39c241a619ffa49e6

- The four picked states match the owner's Follows pictures with 0 differing pixels (ImageMagick AE against pr-assets e73aaa52), and each before matches today's picture.
- Coverage is a pure function over scoped coordinators with tests for all four states and the conflict rule; an argv regression test pins the launcher call to sk-e21's published form.
- `scripts/gate.sh` exited 0 on the merged head (625 window tests).
- No real coordinator was started; the owner's first real try is selecting an epic and pressing Start.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer, Board, Work approvals

🤖 Generated with [Claude Code](https://claude.com/claude-code)
