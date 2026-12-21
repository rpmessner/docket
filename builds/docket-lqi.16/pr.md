## Summary

Tickets: docket-lqi.16

On macOS the window follows the system's light or dark appearance, including a switch while it is open, and no longer looks for the Omarchy theme files there. Linux keeps reading its theme file exactly as now.

```text
where the palette comes from, chosen at the platform boundary
  Linux   the theme file, with the dark fallback (unchanged); system appearance is ignored
  macOS   the system appearance: Light or Dark, using the built-in palettes
          no theme file is read or watched
appearance changes while open
  the system tells the window -> every surface repaints from the new palette
  (editors, the project picker, tooltips, the add-machine fields, pull request cards)
```

## Try it

On the Mac, with Appearance set to Light: start the window: it opens pale. Leave List open with something typed in search and switch System Settings to Dark, then back to Light: the window changes at once each time, without clicking it and without losing the search. The full isolated step is in the ticket's report.

## Evidence

- **Before:** on macOS the window looked for a Linux theme file and stayed dark.
  **After:** tests on Linux drive the Mac policy: system mode supplies no file to read or watch; all four system appearances map to Light or Dark; a live change replaces cached colours on every surface, while a file theme stays put. `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing changes on Linux, and builds never capture a window on the Mac.

**Not verified:** nothing has run on a Mac at this head. Whether the light palette is comfortable to read on screen (hovered status labels on a selected row have the lowest contrast, about 4:1) is yours to judge on the Mac; the exact step is in the ticket's report (`builds/docket-lqi.16/report-r2.md`, Try it).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Where the window's colours come from on macOS only. This is a change to how the window looks on the Mac (a light appearance exists there for the first time) that no picture shows; the only check is yours on that machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
