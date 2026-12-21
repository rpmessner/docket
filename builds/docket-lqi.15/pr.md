## Summary

Tickets: docket-lqi.15

On macOS the window looks native: a standard title bar titled docket with the traffic lights in their usual place, the system font for the interface and prose, and Menlo (then Monaco, Courier) for code. Linux keeps Geist and its current code font.

```text
window options and fonts, chosen at the platform boundary
  Linux   as now: Geist; JetBrains Mono for code
  macOS   opaque native title bar, title "docket" or "docket · <machine>"
          interface and prose: the system font (bundled Geist is not registered)
          code: Menlo, Monaco, Courier
```

## Try it

On the Mac at 658 and 1198 points wide: text is crisp in the system font, code is fixed-width, the traffic lights do not overlap the first row, and the title reads docket. Minimise and restore, and enter and leave full screen: the title and controls come back without overlap. The full isolated step is in the ticket's report.

## Evidence

- **Before:** the Mac window used the Linux fonts and no native title bar.
  **After:** tests on Linux check the Mac font table (system font, no Nerd Fonts, the code fallbacks) and the window options. `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing changes on Linux, and builds never capture a window on the Mac.

**Not verified:** nothing has run on a Mac at this head. The hosted Mac check runs when this batch reaches `main` or when started by hand; I start one full run after the Mac slices in this batch are merged. Hosted tests cannot show what you see on screen: that check is yours, on the Mac, and its exact step is in the ticket's report (`builds/docket-lqi.15/report-r2.md`, Try it).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Window chrome and fonts on macOS only. This is a change to how the window looks on the Mac that no picture shows; the only check is yours on that machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
