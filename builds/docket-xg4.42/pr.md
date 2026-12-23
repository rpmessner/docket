## Summary

```text
footer row (narrow window)
  measure every control at its real width
  fits as is?                                  -> one row, full titles
  else condense: icon-only Check-ins, "1 running"
  still too wide? shorten the epic title inside its button
  below the supported 658 px only               -> main's stacked fallback
```

Tickets: docket-xg4.42
Design: docket-xg4.42 docket-q-3fa1059f38997d80 f7a39cfd7c9027814da8f9323b1ad54f539d5e3ddb606fe5eed4a03dc186662c One row, shorten the title
Visual change: docket-xg4.42/epic-long-658-light: Both coordinator buttons and the capacity controls fit on one row; only the epic title inside its button is shortened.
Visual change: docket-xg4.42/epic-long-1198-dark: The wide footer still shows the full epic title and matches main.

The coordinator footer no longer wraps to a second row anywhere from 658 to 1198 px. Both coordinator buttons keep their full accessible names; only the visible epic title shortens.

## Try it

Narrow the docket window to about 660 px on a repo with an epic coordinator and a long epic title. The footer stays on one row, and the epic title ends in an ellipsis inside its button.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c a54894d1ea452cf4d93543888930c34e930b8771

- Red, then green: `long_initiative_title_shortens_at_658` failed on main because the repo coordinator button fell off the footer row; it passes now. A long-warning test caught the stalled chip overlapping Check-ins until the row reserved room for both coordinator buttons.
- A width sweep in the gate checks every integer width from 658 through 1198 px, in dark and light, with and without stalled work, for no coordinator, a repo coordinator, and a repo plus epic coordinator: every control stays in one row, in order, inside the footer.
- The 658 px After is pixel-identical (AE 0) to the mockup the owner picked; the 1198 px view is identical to main.
- Pictures use made-up data in a private headless Sway.

## Merge Danger

**Door:** two-way

Layout only; the coordinator buttons keep the same handlers.

**Blast Radius:** footer

Below 658 px, outside the supported range, the footer still falls back to main's stacked layout.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
