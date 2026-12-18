## Summary

Tickets: docket-xg4.23
Design: docket-xg4.23 docket-q-d297b184a5c845f9 b9c12479d6eb798f64844605a8028e16999a76aaaca3fb034c6c69a1b82f0fa0 Ring and slash
Visual change: docket-xg4.23/all-projects-1198-dark: All projects lanes and pull request cards use the status marks, word pills beside the colour bar, and bracketed counts.
Visual change: docket-xg4.23/board-reader-1198-dark: Board lane headers and cards show ring, slash and spinner marks; the reader's buttons share one bordered style and its ID uses the ticket ID style.
Visual change: docket-xg4.23/graph-pulls-1198-light: Graph nodes carry the status mark beside the ID, open blockers draw solid and closed ones dashed, with a matching legend.
Visual change: docket-xg4.23/list-658-light: List filters and row pills show the marks at 658 width; counts read "(7)".
Visual change: docket-xg4.23/list-pulls-1198-dark: List and Pull requests share the button kinds, the "1 waiting" pill and muted "Nothing waiting" text.
Visual change: docket-xg4.23/shapes-graph-1198-dark: in dark Graph, every state is readable by shape alone.
Visual change: docket-xg4.23/shapes-list-1198-dark: in dark List, every state is readable by shape alone.

The visual system spec (`docs/specs/visual-system.md`, docket-xg4.15) applied in shared theme and kit code, with the owner's Ring and slash pick.

```text
status marks   Ready ○   Blocked ⊘   Building spinner   Done or Backlog •   (colour is never alone)
buttons        Primary (accent fill)  Secondary (one 3:1 border)  Status (rounded, not clickable)
counts         tinted pill when waiting > 0, muted text at 0; plain totals as (N)
text           muted and closed text clear 4.5:1 on every fill; one separator " · "; one ticket ID style
words          "picture" everywhere, never "screenshot"
active tab     2px accent bar
graph          solid open blocker, dashed closed blocker; docket-dnc.31's pulse ring re-centred on the new mark
```

## Evidence

Captured: 1d894a5db319efccf85f616f835f9c4c7dc1d0b2 2b321f6aed57ee199814354f27920019e875e0a7

Made-up projects (harbor, beacon), dark and light, 658 and 1198.

- Contrast tests: control borders clear 3:1 against every pane fill; muted and closed text clear 4.5:1 on solid fills and 15% washes in dark, light and low-contrast palettes.
- Greyscale captures show every state by shape alone.
- A source scan finds no user-visible "screenshot".
- `graph_node_marks_clear_ids_and_pulse_ring_is_concentric`: with no pulse nothing is drawn outside the mark; while pulsing, the ring has equal margins on all sides, stays inside the card, clears the ID and leaves Ready's hollow centre open. An extra still with the pulse on was checked by the coordinator.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** every screen

A shared style change touches all six screens. Layout changes only where a style swap forces it (mark widths, the 2px tab bar).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
