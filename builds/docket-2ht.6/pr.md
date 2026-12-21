## Summary

Tickets: docket-2ht.6
Design: docket-2ht.6 docket-q-63594fd8262ea255 a9ddab57e187588304000094f71ad2a2aaf205fbc37be1621550e7d45b2bc470 Footer popover
Visual change: docket-2ht.6/all-current: the footer shows a green "Check-ins" button beside Build limit; its popover lists each enrolled machine as Current.
Visual change: docket-2ht.6/updating: "2 updating" in yellow; machines show Building or Ready to relaunch with running and target revisions.
Visual change: docket-2ht.6/failed: "Check-ins: 1 failed" in red; the failed machine lists first with its error and "Still on <revision>. Retrying."
Visual change: docket-2ht.6/delayed-failure: a failure that arrives after a later success stays Current, with a note that it was ignored.
Visual change: docket-2ht.6/missed-checkin: a machine silent for over 15 minutes shows as Stale in orange.
Visual change: docket-2ht.6/none-enrolled: with no machines enrolled the button reads "0 enrolled" in muted text.
Visual change: docket-2ht.6/closed-failed: the closed button alone carries the worst state at narrow widths ("1 failed").

Machine update check-ins (spec `docs/specs/bootstrap.md`, decisions 5 to 7). Each enrolled Mac reports its update progress to the desktop, and the desktop window shows the worst state in the footer.

```text
viewer updater (Mac)                         desktop
  after each update step
    sanitized check-in (alias, enrollment id from the token hash, stage, revisions, error code)
      hc exec --on desktop -- docket updater check-in --json   ->  reconcile (state machine)
    failures queue locally while offline, sent on reconnect         <data_dir>/checkins.json (0600, locked)
window footer: Check-ins: N <worst>  ->  popover of machines (no retry or relaunch buttons)
worst: Failed > Stale > Updating > Current > 0 enrolled
```

- Check-ins are deduplicated per attempt; a late failure never replaces a newer success; silence over 15 minutes is Stale.
- New CLI: `docket updater check-in`, `check-ins` and `check-in-table` (all `--json`).
- The popover opens upward, closes on Escape or an outside click and returns focus to the button. It never opens together with the Build limit menu, and shows "Could not read machine check-ins." if the registry can't be read.

## Evidence

Captured: 67668606b50646939b06fc6cc4eb2d8d0122e616 a7305dd3a2c0e48e466dff8647f614f135444bf1

Made-up machines (cedar-mac, birch-mac), dark and light, 658 and 1198.

- The check-in state machine is tested over its whole table (5 states by 8 events), plus payload validation, deduplication, the late-failure guard and staleness.
- CLI tests for ingest and listing; updater script tests for the pending-report queue and the hc delivery check.
- Window tests for the popover toggle, Escape, outside click and the Build limit exclusion.
- Full gate recorded with closeout at the head.

**Not verified:** a real Mac sending check-ins to this desktop; that needs a Mac update after merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Adds a new private registry file and a check-in send step to the Mac updater. If sending fails, the updater keeps going and queues the report; it never blocks an update.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
