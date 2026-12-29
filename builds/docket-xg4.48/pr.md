## Summary

```diff
 eligibility_with_parent(ticket)
   closed                          -> Closed
   building, not held              -> Building
   ready (parent and blockers ok)  -> Ready
+  deferred, no open blocker, no hold, parent ok -> Backlog
   otherwise                       -> Blocked
```

Tickets: docket-xg4.48
Design: docket-xg4.48 docket-q-4dbfc42101517861 70be029cc7643083fa7af710713f7a5669e914ceead8f8fe808e6d0aa28050ac Muted Backlog (mockup)
Visual change: docket-xg4.48/backlog-and-blocked-1198-dark: Three deferred cards turn muted with the stack icon and say Backlog; the real blocker stays red.
Visual change: docket-xg4.48/backlog-and-blocked-658-light: The same cards in the narrow light window.
Visual change: docket-xg4.48/blocker-wins-1198-dark: A deferred ticket with an open prerequisite stays red beside the muted Backlog card.
Visual change: docket-xg4.48/blocker-wins-658-light: The same precedence in the narrow light window.

On the Graph, a deferred ticket with no open blocker now looks muted and says Backlog instead of red Blocked. Open blockers, closed parents and holds still show red. The legend, breadcrumb and epic picker use the same mark, and the count chips count Backlog on its own.

## Try it

Open Tickets → Graph on an epic with deferred work. A deferred ticket with nothing blocking it is a muted card with a stack icon and the label Backlog; a ticket waiting on an open prerequisite is still red and says Blocked. The legend lists Backlog with the same mark.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c e3f22975c0c3b3168956fb96b06ba029b749270c

- Red, then green: `deferred_without_an_open_blocker_is_backlog` read `Blocked` before and `Backlog` now. `open_blocker_wins_over_backlog` and `unblocked_ticket_stays_ready` pass before and after.
- `cargo test -p docket-core --lib graph::` passed 23 tests and `cargo test -p docket-window --lib graph` passed 64, including the legend, counts and both widths. The full gate passed.
- The recaptured Afters differ from the accepted ones only in a spinner glyph caught at a different point in its rotation.
- Pictures use made-up data in a private headless Sway, cropped to the Graph pane.

## Merge Danger

**Door:** two-way

A display state only: no persistence or wire-format change, and backlogging itself is unchanged.

**Blast Radius:** Graph

Readers of the Graph state (counts, legend, epic picker) now see a Backlog state they count apart from Blocked.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
