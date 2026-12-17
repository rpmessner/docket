# docket-21m fix round 1

Report: `~/dev/utils/docket/builds/docket-21m/report-r2.md`

I compared `after/far-board-1198.png` with `after/local-board-1198.png`. The owner asked for the far tab to look the same as Local; these still read as two different screens. Fix, then recapture the full set:

1. **Board overview.** Local's Board opens on the epic overview (All/Active/Cross-blocked/Idle/Finished chips; one row per active epic with Blocked/Ready/Building/Done counts; Finished below). The far Board opens on a search box, a disabled Epic map button and lanes. Build the same overview from the far ticket snapshot (parents and statuses are in it); if a count truly cannot be derived, show it disabled with the reason, but the rows, chips and order must match Local. Lanes stay the 1–2 epic case, as on Local.
2. **Coordinator in the footer.** Local shows the coordinator line in the bottom bar (`Coordinator: docket` + Focus, stalled chip, running count, build limit). The far tab puts it in a card at the top of the decision pane and leaves the footer nearly empty. Use Local's footer for the far machine's coordinator, running count and limit.
3. **Names, not addresses.** `Coordinator: studio_mac/t42` shows a terminal address; Local says `Coordinator: docket`. Use the project name.
4. **Stray explanation lines.** "Inbox and Answered are local only." sits above the coordinator card, and "Epic map is local only." beside a disabled button. Put each reason on the disabled control itself (the shared disabled reason or tooltip pattern), not as a loose line.
5. **Header strip.** Local has no second row; the far tab adds `studio_mac · docket` + `Tickets read 0s ago` + Refresh and then the "Actions apply to studio_mac only." band, pushing content down 60px. Keep the "Actions apply…" line (owner pick in 4bo.16) and fold the freshness chip and Refresh into it as one row.
6. Re-run `ux-critique` on the pairs, recapture all 22, update the manifest and the Remaining differences list, gate, and report to the path above.
