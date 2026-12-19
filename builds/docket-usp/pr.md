## Summary

Tickets: docket-usp
Design: None: nothing a user sees changes.

README for epic docket-2ht (machines follow desktop installs), which closed today. New section **Machines follow desktop installs**, between "Another machine's tab" and "Coordinators on another machine":

```text
### Machines follow desktop installs
  what an enrolled machine does   poll every 5 min, build the desktop's revision, relaunch on click
  Enroll / Check                  scripts/bootstrap --enroll --desktop NAME, --check
  Revoke / Remove                 scripts/bootstrap --revoke, --remove
  revision line table             8 states, labels quoted from machines/revision.rs
  when a machine is stuck         Details, --check, schedule-status.json, launchd logs / systemd units
```

## Evidence

The build checked each command, flag, interval, unit name and status value against the code at the head: `scripts/bootstrap --help`, `POLL_SECONDS = 300` and the unit names in `scripts/schedule_os.py`, the status values written by `scripts/updater_schedule.py`, and the state labels in `revision.rs`. Machine names are only my_mac and work_mac. Nothing to try in the window; it's README only. Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** README

🤖 Generated with [Claude Code](https://claude.com/claude-code)
