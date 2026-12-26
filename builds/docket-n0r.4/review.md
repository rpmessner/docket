# Review: docket-n0r.4

Coordinator t805, 2026-12-26. `report.md` (4f89125e) and `report-r2.md` (15d9a38a). Accepted after one fix round.

- Readiness follows the `go` setting only for projects with the `follows` marker: every ticket (no inheritance from an epic), epics (today), bugs and chores alone (never visual). Unreadable settings with no last good copy: every ticket needs its Go. No marker: unchanged.
- A ticket that starts alone carries `started_by: "settings"` in ready, show and the snapshot, a history note, and never a `go` mark or an approver (`go_approver` returns none). The owner's Go still wins, also through the remote batch path.
- Round 2 fixed: the window showed a new "Started by settings" label with no pictures (now shows as no Go, as today; docket-n0r.5 designs it); `approved_by` named the ticket itself; the started-alone marker sat outside the guard's settings paths (now under `<data>/docket/settings/started-alone/`, first line the ticket type); owner Go through the remote path was refused.
- Known: a forged marker on a real bug or chore would count; the guard on the settings path protects it.
- Skills coordinator filed sk-04s.7 for go-state and the slot ranker to read `started_by`.
- Gate: gate.sh ok at 15d9a38a. Publish reruns it.
