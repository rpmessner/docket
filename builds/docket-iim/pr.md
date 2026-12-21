## Summary

Tickets: docket-iim
Design: docket-iim docket-q-69f974f4bcdadfaa 156a88065900a3999e447282c2e4557c50d9075a60257144aa5de1b9b36d8f33 Pill

A staged update shows as a pill beside Local in the machine bar. Clicking it relaunches into the new build and restores where you were (machine, project, screen, ticket, question and drafts). Relaunch is click-only (docket-q-64921f1ae64ea5c5).

```text
pill state (from schedule-status.json + candidate receipt)
  None         no staged update: nothing shown
  Fresh  <2d   quiet green "Relaunch to update"
  Aged   2–6d  amber "Ready for N days · Relaunch to update"
  Urgent 7d+   stronger amber
  Saving       "Can't relaunch · Saving draft…" (no relaunch)
  Relaunching  "Relaunching…"
  Failed       red "Update build failed · Retrying" (no button)

click (Fresh/Aged/Urgent)
  save relaunch-session.json (0600)
  updater_schedule.py --relaunch --wait-pid <pid>
    close window → activate generation → launch → verify source_sha
    roll back on failure
  new window restores session
```

Visual change: docket-iim/fresh: quiet green "Relaunch to update" pill beside Local, 1198.
Visual change: docket-iim/aged-wide: amber "Ready for 5 days · Relaunch to update" pill, 1198.
Visual change: docket-iim/fresh-narrow: green pill at 658, Projects stays on the first row.
Visual change: docket-iim/aged: amber pill at 658 on one line.
Visual change: docket-iim/relaunching: "Relaunching…" while the handoff runs.
Visual change: docket-iim/failed: red "Update build failed · Retrying" with no button.
Visual change: docket-iim/saving: "Can't relaunch · Saving draft…" while a draft is being written.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e cf6f61d26408cbb7d34194220bc87befbfa052b7

Made-up data (fictional rail project), 658 and 1198, dark and light.

- The update machine's full transition table, reachability and refusals (unit tests in `update.rs`).
- Real-render window tests: every state, click and keyboard activation, saving then ready without relaunching on its own, failed refuses, crowded machine bars, far machine views, and draft and selection restored across a relaunch.
- Updater checks (35): `ready_since` kept across repeat and offline polls, a failed build refused, and the full `--relaunch --wait-pid` close, swap, relaunch and verify handoff.

**Not verified:** a live Mac install and relaunch through the LaunchAgent; that runs as a Mac check on work_mac before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Relaunch replaces the running window. A failed handoff rolls back to the old generation, and the session file is removed on error.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
