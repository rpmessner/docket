## Summary

Tickets: docket-a05
Design: docket-a05 docket-q-7dcc2c03654f09c5 327029c30fb38a7840adc73096a70a655cfaac74dab943cfaca61e1ba048c6d0 Marker

Visual change: docket-a05/marker-rest-dark-1198: a dot on the Local tab marks a window running a different revision than the installed CLI
Visual change: docket-a05/newer-dark-1198: the card for a newer install offers Relaunch
Visual change: docket-a05/newer-dark-658: the dot stays anchored to the tab corner at 658
Visual change: docket-a05/older-dark-1198: the card for an older install
Visual change: docket-a05/unknown-dark-1198: the card when the window's revision is unknown

The window marks when it and the installed CLI are different revisions, and offers to relaunch, as you picked under Marker. Your answers to docket-q-b0a52a002a21cce2 and docket-q-72d8b235fb91c7ba are in:
- **Dot position:** the dot stays anchored to the tab corner.
- **Different revisions:** this state stays as built.
- **Relaunch fails because docket won't start:** the card says "Couldn't relaunch: the installed docket didn't start. Reinstall it, then try again."
- **Relaunch fails because drafts couldn't be saved:** the card says "Couldn't relaunch: your drafts couldn't be saved, so the window stayed open."

In both failure cases the raw error and path go only to the window's log, as a `relaunch_failed` record.

```text
CLI command  -> compares its source SHA with the running window's -> one stderr line if they differ
window       -> mark on the Local tab -> card: newer / older / unknown / different revisions -> Relaunch
Relaunch     -> save drafts -> start current_exe() -> new window; on failure the window stays open, with copy plus a log line
```

## Evidence

Captured: d84186e2ec45ce344b73c60c5e71c6914c0af9fa 3be1987ca3857cc6035290e125928ec8c37c15f9

- **Captures:** the build ran a real window in its own headless sway, with made-up revisions and real pointer clicks. All five were retaken at the tip and head above. Each after differs from your approved picture by 0–223 px: text anti-aliasing, the header reading "window unknown" where the mockup showed a revision, and at 658 the anchored dot.
- **Live checks:**
  - A broken installed binary leaves the window open with only your sentence on screen.
  - A successful relaunch starts the new revision.
  - The CLI warns once on a mismatch and stays silent when the revisions match.
- **Tests:**
  - `failed_relaunch_shows_the_owner_copy_and_logs_the_path` and `drafts_save_failure_shows_the_owner_copy_and_logs_the_error` both check that no path or raw error is painted.
  - `leaving_failed_drops_the_failure`.
- **Not pictured:** the relaunch-failed card, since you approved its copy rather than a picture. Its capture would show a local path in the old copy.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** window top bar

- **New log kind.** An older CLI's `ui events --summary` skips the new `relaunch_failed` line and still exits 0, checked with real binaries.
- **Open, minor:** the dot and the pill can't be reached by keyboard.
- **Third-party:** a Wayland keymap panic in GPUI 0.3, seen once.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
