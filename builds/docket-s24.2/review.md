# Review: docket-s24.2

Coordinator t805, 2026-12-25. `report.md`, head `5deee8c0`. Accepted.

- Schedule: parked repos are never listed in the background; repos something needs fresh (selected, on screen, go-ready ticket, live build, waiting notice, approved unmerged PR) keep 60 s; everything else moves to a new 5-minute idle trigger. Opening a repo or its screen still reads at once; Approve and manual refresh bypass the schedule.
- The readers table covers Go pickup, slot rosters, wake notices, merge detection, the stalled list, Approve and badges; each needing fresh data stays at 60 s. Parked repos count as settled so first-listing waits don't hang.
- Visible lag accepted by the coordinator (within the owner-approved ticket text): an unselected idle repo's pull request count badge can be up to 5 minutes old.
- Call counts from the window's own tick with a stub `gh`: 22 to 14 list reads in 10 minutes for two repos with one selected; 3 with the other parked.
- Gates: gate.sh ok at 5deee8c0. Publish reruns it.
