# Footer: scoped numbers, named actions (docket-xg4.21)

## Goal
Every footer number says what it counts, the global coordinator shows its state rather than a terminal ID, every footer action names what it does, and the stalled count opens the stalled tickets.

## Why
The design critique of 2026-12-17 (F16) found the footer mixing numbers for all projects ("7 running", "Build limit: 10") beside a repo's own coordinator, the raw terminal ID "t1dx" in All projects, a bare "Start" beside "Covered by the repo coordinator", and an "N stalled" pill that looks like a button but does nothing. Success: the owner can read the footer without guessing scope, and every control in it does what its label says.

## Non-goals
- No change to how capacity, limits, coordinator state or stalled are computed.
- No change to the build-limit menu's choices.
- No new footer items.
- Failure even if it works: the footer growing to two rows at 1198, or losing information at 658.

## Decisions
1. **Scoped numbers (owner).** Running shows "7 running in all projects". The limit control reads "Limit for all projects: 10" ("Set limit for all projects" when unset). A repo with its own limit adds "docket: 2 of 3" (repo name, running, repo limit). "Running: unknown" becomes "Running in all projects: unknown".
2. **Global coordinator state, not ID (owner).** "Global coordinator: t1dx" becomes "Global coordinator · Live". The terminal address moves to the hover tip. Other states keep their wording.
3. **Named Start (owner).** On an epic, the action beside "Covered by the repo coordinator" or "No coordinator" reads "Start epic coordinator". The global footer's Start reads "Start global coordinator".
4. **Stalled opens List (owner).** "N stalled" is a button. Pressing it opens List filtered to Stalled (the state defined in the status vocabulary spec, docket-xg4.24). Its tip reads "Show stalled tickets". It keeps the stalled color and gains a button border and hover.
5. **Compact footer (agent call).** At 658 the words shorten in this order: "7 running" with the scope in the tip; "Limit: 10" with the scope in the tip; the repo share stays. Actions keep their full names.

## UI states and copy
- Running known / unknown; limit set / unset; repo limit present / absent.
- Global coordinator: Live, Missing, Ended, Several, Offline, Starting, Focusing (unchanged wording except Live).
- Stalled: hidden at 0; "N stalled" button otherwise.

## Acceptance checks
- Window tests at 658 and 1198: footer text matches decisions 1 to 3, and the terminal ID appears only in the tip. Baseline: today's "7 running", "Build limit: 10", "Global coordinator: t1dx", "Start".
- Pressing "N stalled" opens List with the Stalled filter on and shows exactly the stalled tickets.
- The footer stays one row at 1198 in a repo with its own limit and a global coordinator.
- From outside the code: the owner picks the pictured footer before it builds.

## Verification plan
Window input tests through real rendering for text, tips and the stalled button. Before and after captures (made-up data, 658 and 1198, dark and light) of a repo footer, an epic footer and All projects.

## Ask-first boundaries
- Changing what counts as stalled or running.
- Adding footer items or moving controls out of the footer.

## Left to the builder
Exact separators and the stalled button's border within the kit styles; the pictured footer comes to the owner as options.

## Depends on
The Stalled filter from docket-xg4.24; build after it.
