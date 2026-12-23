## Summary

Tickets: docket-xg4.42
Design: docket-xg4.42 docket-q-2aebe0f881676580 f2677c85493197ea510f0af8afc3f8c061ccca972d47cf401717cd0bdc17eab7 Condense
Visual change: docket-xg4.42/start-658-dark: No coordinator and Start coordinator fit beside the stalled chip, with an icon and `1 running` on the right.
Visual change: docket-xg4.42/start-658-light: The same one-row Start layout fits in light mode.
Visual change: docket-xg4.42/epic-658-dark: The epic title, coordinator status, Focus, and the stalled chip fit in dark mode.
Visual change: docket-xg4.42/epic-658-light: The same one-row epic layout fits in light mode.
Visual change: docket-xg4.42/epic-900-dark: The Focus button and stalled chip sit side by side. Check-ins and `1 running` leave room for the epic title and status.

At narrow widths the footer stays one row and no control is cut off: the owner's **Condense** pick.

```text
footer render
  measure the full row (font, controls, chip, gaps, padding)
  fits in the width left after insets and borders?
    yes -> full labels, as today
    no  -> Condense: Check-ins becomes its icon (same action, keyboard focusable,
           accessible name "Check-ins"), the right-hand text becomes "1 running";
           the tooltips keep the full details
  the stalled chip never covers Focus
```

The switch comes from measured space, not a fixed breakpoint. Long coordinator names and stale-address details still shorten with an ellipsis, as before. They don't make the capacity controls condense on their own. No Resume control and no window minimum were added.

## Try it

Narrow the docket window to about 658 px with a stalled ticket. The footer stays on one row, Check-ins shows as an icon, and the right side reads `1 running`. Tab to the Check-ins icon and press Enter: the usual popover opens. At full width the footer is unchanged.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 615ec0cbc2e638a866ffbb1a70e24373faf2e876

- **Pictures:** each of the five Afters matches the owner's picked `condense.png` exactly (`magick compare -metric AE` 0). At 1198 px the footer is unchanged in both themes, also AE 0. They are native captures of made-up data, with no tab bar in frame.
- **Width sweep:** window tests cover every width from 1198 down to 658 px, with 12 combinations of coordinator state, stalled chip and theme (6,492 layouts), and no control is cut in any of them.
- **Regressions caught:** the 900 px test fails on the base, because the chip crossed Focus. Turning the switch off makes the switch test fail.
- **Fixed during the build:** the full gate caught a long coordinator name at 1198 px and a stale address at 1000 px condensing too early. Both are fixed, and their tests pass.
- **Below 658 px** (outside the tested range): the footer stays one row at 600 and 480 px. At 360 px the existing Check-ins cutoff hides its trigger.
- **Gate:** `scripts/gate.sh` passes at e3af2e09.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer-layout

Only the footer's layout changes. docket-mrx (footer coordinator button) is also queued; merge main if they meet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
