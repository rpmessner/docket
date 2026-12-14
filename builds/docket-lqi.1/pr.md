## Summary

A draft spec for running the docket window on macOS: `docs/specs/macos.md`, requirements M1 to M17, each with how it will be checked and whether that needs a real Mac. The main spec's line listing a macOS window as a non-goal is changed to point here. No code.

```text
docs/specs/macos.md
  Owner questions      five choices, pending, each with a recommendation
  M1–M2    first window: one window crate, platform differences behind the existing boundary
  M3–M8    host services: paths, addressing a window from the CLI, launch, file watch, protected reads, journal
  M9       tools: git, gh and Herdr optional
  M10–M12  input: Command keys, swipe for history, pan and pinch in the Graph
  M13–M15  desktop: fonts and chrome, light and dark, notifications, captures
  M16–M17  hosted checks and installation from dotfiles
```

Five requirements depend on answers the owner has not given yet (they are on his Questions tab): where files live (M3), how the window is launched (M5), shortcuts (M10), how builds capture (M15), hosted checks (M16). The spec marks them pending and uses the recommendation; the pending choices block only the work that depends on them, not the first trial.

The report proposes twenty slices (A to T). The first is the smallest thing the owner can run on the Mac: build from source, open a real ticket, compare with the command line. Tickets are filed after this spec is accepted.

## Evidence

Nothing can be tried: this is a document.

- Each of M1 to M17 carries a labelled check; every item in the epic's list maps to a requirement.
- Read from the pinned GPUI source, not from memory: offscreen drawing is available on macOS; notifications need an app bundle; a finished swipe maps to navigation, but whether the system two-finger gesture arrives is unproven and is a hardware test.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- Nothing was run on a Mac. Every native behaviour in the spec is a requirement with a check, not an observation.
- The five owner answers are outstanding; the affected sections will be reconciled when they arrive.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Documents only. It does change the stated scope of the project: the window on macOS stops being a non-goal.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
