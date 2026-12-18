## Summary

Tickets: docket-2ht.3

Design: None: nothing a user sees changes.

An enrolled machine's updater checks the desktop's install receipt at login, wake, reconnect and every five minutes, with no window running, and hands a verified newer revision to the updater core.

```text
schedule (docket_fsm table beside the updater's; exported as `docket updater schedule-table --json`)
  Unscheduled --Register (enrollment grant)--> Scheduled
  Scheduled --Login | Wake | Reconnect | Timer--> Reading
  Reading --Current | Newer--> HandOff to the updater core
  Reading --Incompatible (unknown receipt version)--> Incompatible, report, no activation
  Reading --Unreachable--> Offline (keep the last working version, stay quiet)
  any --Revoke--> Unscheduled, withdraw the OS job

receipt check (scripts/updater_schedule.py)
  pinned desktop: name and Herdr id must both match before `hc exec`
  exact keys only (version, generation, source_sha): no commands, URLs or paths taken
  source_sha must be in the official source's published integration history
  generation must be newer (high-water mark under a lock): older, replayed, conflicting refused
  never relaunches an open window: an open window gets Ready

OS jobs (user level, no root; installed and removed only through enrollment)
  Linux: systemd user timer (5 min), login service, wake/reconnect watcher
  Mac: LaunchAgent org.docketapp.docket-updater (RunAtLoad, 300 s, network change)
```

## Evidence

- **Before:** nothing checked the desktop for updates; enrollment (PR 325) had no schedule.
- **After:** the schedule table is checked exhaustively (65 state/event pairs, all 5 states reachable, HandOff, ReportIncompatible and WithdrawJob invariants). Updater checks (32) cover each trigger, same receipt no-op, closed-window activation, open-window Ready without relaunch, older/replayed/conflicting/malformed/injected receipts, unknown version stopping activation, unmerged SHA refused, retargeted desktop alias refused, offline catch-up straight to the latest generation, grant withdrawal and a fresh worker per token. Enrollment tests cover unit and LaunchAgent generation, refusal without a grant, idempotent reinstall and withdrawal on revoke.
- Review fixed: concurrent triggers could regress the high-water mark (now under the consent lock); systemd quoting for paths with spaces; reinstall no longer bounces a running job.
- `scripts/gate.sh` passed.
- **Not verified:** real `systemctl --user` / `launchctl` and real Herdr polling; the owner tries those later on work_mac in a throwaway home.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Nothing is scheduled on any machine until the owner enrolls it; revoke withdraws the job.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
