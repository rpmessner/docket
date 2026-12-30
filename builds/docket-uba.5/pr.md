## Summary

A project can now switch to the board. `docket column switch` runs once per project, and only when the owner asks. It refuses unless:
- the owner confirms the old launchers are stopped;
- the preview is unchanged since the owner saw it;
- every uncertain card has the owner's answer.

A switched project uses saved columns to decide what may start and rejects the old controls (Go, pause, hold, First). A project that hasn't switched keeps the old flow exactly as before. **This PR switches nothing.** Docket itself switches only when the owner runs the switch, after the steps under Try it.

```text
docket column preview --json     → every open ticket's proposed column, plus the uncertain ones
docket column switch …           → owner only; refuses a stale preview, unanswered cases, or running old launchers
                                   writes one cutover record under the machine slot lock
switched project
  admission  → only cards saved in Ready get slot grants; a recorded wait removes the grant, clearing it returns it
  controls   → Go, pause, hold and First are refused
  window     → Home opens on the board
unswitched project → unchanged
```

These are kept through the switch: open questions, approval receipts, running builds and closed tickets' history. Epics and planning maps only group work and never get a card. A deferred ticket stays in Backlog even if it carries an old Go or a trial Ready move.

The owner's instruction d40203ed9e16 is part of this. The "Planning you're doing in chat" state is gone (`Target::Planning` and its match in `ticket_state.rs`), and a test checks that an epic or planning map never shows as blocked or waiting on the owner. The owner's runbook is in `docs/coordinator.md`.

Tickets: docket-uba.5

## Try it

Without switching, from docket's main checkout run `docket column preview --json`. On this repository today:
- 725 closed tickets go to Done.
- Running builds go to In progress.
- The waits already on file go to Blocked.
- Three cards are uncertain:
  - docket-nwi.70 and docket-nwi.71, where the owner answered Backlog in docket-q-893b2315d003d192;
  - docket-boo.13, where it's still open whether it is built.

Before docket switches for real, in order:
1. sk-04s.20 lands, so skills' dispatch reads `docket capacity` and `docket ready` instead of `docket ready --go`.
2. The owner stops the old launchers.
3. Take a fresh preview.
4. Run the switch.

## Evidence

- Replays in a scratch copy cover:
  - a running build, and an open pull with its exact-head receipt;
  - refusing a stale preview and an unanswered one;
  - slot grants coming only from Ready;
  - wait and clear;
  - reopening a closed card;
  - a second project staying on the old flow.
- The seven board window tests pass.
- At aab4f871, on main 9424b46b, Rust 1.101.0 with a private empty data folder, these pass:
  - formatting, clippy with warnings denied, and the no-desktop build;
  - `cargo deny --locked check`, lint floor, text guard, the script and Mac tests, `docket check`, and `git diff --check`.
- The workspace tests had one failure, main's known `owner_unfixable_picture_offers_send_back`, which docket-4u1 is fixing.
- The slot check (`verify-slots.sh`, 6 model cases and 4 lock tests) and the collision check (`verify-collisions.sh`, 15 cases) passed at 352db23c, just before merging #703.

## Merge Danger

**Door:** two-way to merge, since nothing switches. Each project's switch is one-way once its old fields are removed, and only the owner triggers it.

**Blast Radius:** large once a project switches. Every build start and wait goes through saved columns, and skills' dispatch must change first (sk-04s.20).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
