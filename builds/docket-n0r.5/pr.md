## Summary

```text
Projects menu (option B)
  <ProjectRow> two lines: name, then "Starts from <type> · N changed"
    hover: drag handle, pin, park, settings (icons)
  drag to reorder (Alt+↑/↓ too); parked and failed rows; no Production/Prototype dropdown
Project settings screen (gear on a row)
  header: ‹ Back · Settings · <project> · Starts from <type> · Change type · N changed · History
  <StepList> before the build / after the build / after the merge / not yet here
    each step: current choice, "changed" pill against the template
  <StepPane> options, Template · Use this, risk items, size limit from a visible list
  <WhatWillHappen> examples with their new outcome and a "Was:" line
  footer: N unsaved · Discard · Preview and save
    <Preview> plain-word changes, looser/stricter, Why? (optional) saved with the version
```

Tickets: docket-n0r.5
Design: docket-n0r.5 docket-q-8f759ba1e7de5367 a5b97d7cd213f1a91831aa9e7db25a8e6e49eea7da81f7950114cedca4d54072 B: two lines, icons on hover
Visual change: docket-n0r.5/menu-open: Projects menu rows on two lines, no type dropdown, settings in the row
Visual change: docket-n0r.5/menu-hover: pin, park, settings and drag handle as icons on hover
Visual change: docket-n0r.5/menu-drag: drag a row to reorder
Visual change: docket-n0r.5/menu-parked: parked projects and bringing one back

The owner asked for a cleaner Projects menu (icons, drag to reorder, no Production/Prototype dropdown now that each setting can change) and kept the settings pages, which this builds from the round 1 mockups. Projects that don't follow settings keep "Change type" on the settings screen, with the loosening confirm (owner's option A).

## Try it

Install, then open the Projects menu: rows show two lines, and hovering one shows drag, pin, park and the gear. Click the gear. Pick "Epics cover their tickets" under Starting work, press Enter, type a reason in Why?, press Enter to save, then H: History lists the reason. Open Approve and tick the size box: the limit list, "Template: no limit · Use this" and a "changed" pill on the step show.

## Evidence

- **Before:** the Projects menu had up/down buttons, a type dropdown, and Park and Pin buttons on each row; there was no settings screen.
- **After:** window tests for the menu, drag, settings view model, plain-word preview, Why? saved with the version, Template / Use this, the size list and the "Was:" examples (all `projects::settings` tests pass). Captures from the real window in a private headless Sway with made-up projects; settings states are under the table. `scripts/gate.sh` passed at the pinned head.

Captured: b5ff03021482e96b665b3a695fdb2765091e33ba ea642d7fa6bc9f157a2d7038e3422876c5576f15

Differences from the mockups: the preview shows plain lines with a left bar, not shaded blocks; the header is two lines, with Back and Change type; in a 520 px high window the options card shows only its first row.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The Projects menu and a new screen change for every project; the menu's keys change (Alt+arrows reorder). Settings save through the existing store format, with `why` already in the version. No project follows settings yet, so saved settings change no build behaviour.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
