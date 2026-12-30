## Summary

Triage follows the project you have selected: with one project, First, In turn and Paused show and count only its tickets; with All projects, nothing changes.

```diff
 Shell::triage_projects
-  every active project
+  cards and counts: the selected project (as Home's home_scope does), or all with All projects
   reasons, places and blockers: still worked out from every project
   First place numbers: kept from the one machine-wide list
   ↑ / ↓ on a First card: passes the next card shown; other projects keep their order
 project switch
   restores the project's saved tab (unchanged); with none saved, stays on Triage and selects one of its cards
```

Tickets: docket-8xg.8
Design: Specified: the owner described the look
Visual change: docket-8xg.8/one-project: with Harbor selected, Triage shows and counts only Harbor's tickets; First keeps places 2 and 4
Visual change: docket-8xg.8/all-projects: All projects is unchanged (pixel for pixel)

## Try it

After install, open Triage and pick a project in the Projects menu: the cards and the three counts are that project's only. Choose All projects to see the full order again. With one project selected, open a card that waits on another project's work: that work is still named.

## Evidence

Captured: 5ba9503463e30d4aba7fbd0091ad83a90ccbd7c4 ec221a24afd29dcb95f0e54f9c1d36192fcfdb4c

Both sides come from regular builds in a private Sway session at 1600 × 1000, dark theme, with made-up Harbor and Orchard projects, isolated Herdr and a stub forge. The issue-chat banner belongs to the test setup on both sides.

| Change | Before | After |
| --- | --- | --- |
| docket-8xg.8/one-project | ![before](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/one-project/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/one-project/build-after.png?raw=true) |
| docket-8xg.8/all-projects | ![before](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/all-projects/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/all-projects/build-after.png?raw=true) |

Other states, after: switching projects ![after](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/extras/build-switch-projects-after.png?raw=true), a blocker in another project ![after](https://github.com/rpmessner/docket/blob/9abd8fd9b070ca125034defd2b6ec53f5824ec90/docket-8xg.8/extras/build-cross-project-blocker-after.png?raw=true)

- Reproduced the leak in a private window and in a window test that failed before the fix. The new test covers all five of the ticket's checks; 14 focused Triage tests pass, including the existing saved-tab test (a switch to a project whose saved tab is List still opens List).
- `cargo test --workspace --locked` passed (2,797 tests, after merging main with #680). Formatting, the no-desktop build, `docket check`, lint floor, text guard, `cargo deny` and both script suites passed.
- **Not passing yet: lint.** `scripts/gate.sh` stops at Clippy because this machine moved to Rust 1.101. Clippy gives the same eight findings on main and on this branch, none in this change; docket-cc1 fixes main's.

## Merge Danger

**Door:** two-way

**Blast Radius:** Triage

Changes only what Triage lists and counts. First's order, pauses and the ticket page's First and Pause controls are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
