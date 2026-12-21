## Summary

Tickets: docket-1ph.1
Design: docket-1ph.1 docket-q-7ca9373679d25b8e a0420221f4c6b618816a5d390592fff8ac7e5565ea98f9b9938217ab7a938db3 Ticket mark
Visual change: docket-1ph.1/your-steps-wide-dark: a step record the window can't read shows a tinted Step unreadable warning with its ID and "Update docket to read it.", with no checkbox or actions; readable steps below keep their controls (1198, dark).
Visual change: docket-1ph.1/your-steps-narrow-light: the same warning at 658, light.

```diff
 Your steps, one record unreadable (newer docket, or damaged)
-  whole list replaced by a repository error; readable steps hidden
+  ⚠ Step unreadable · Update docket to read it.   (step ID beneath; no Done / Cannot do)
+  readable steps, unchanged, in order
 docket step list [--json]
-  exit 2 on the first bad file
+  readable steps listed (same JSON shape); one stderr warning per unreadable file
 step show / Done / Cannot do on a record: still strict
```

It reuses the warning style from #449 (holds and questions). A bad file never falls back to an older readable copy, and never blocks a different, readable step.

**Differs from the pictures:** the list sits under the Needs you tab (from #451); the picked pictures used the older Your steps tab.

## Evidence

Made-up data (a fictional Museum Tours fixture), native window in headless Sway.

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 4d24a023cb2712888efc41884a1cffbaef3dae33

- **Before:** with one step file carrying a future field, `step list --json` exited 2, and the window showed a repository-wide error and hid both readable steps.
- **After:** 24 CLI step and help tests and 3 rendered unreadable-record tests pass. The CLI test refuses both outcomes on the bad record, checks both files byte for byte, and completes a readable neighbour while the bad file is still there.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 4d24a023 on base 40833877.
- **Not verified:** native macOS and a live paired machine.

## Merge Danger

**Door:** two-way

**Blast Radius:** your-steps

Only how an unreadable step record is shown and listed; reads that need a complete set stay strict.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
