---
id: docket-9db
title: "Routine for Mac work: run Mac checks on the Mac and port skills/dotfiles fixes to its repos"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-e7x","docket-lqi"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 289 (owner approved). Dry run: docket-9db-watch-1 passed at ae268615; port docket-9db-port-1 (sk-ap4, 8945facaa29b) blocked at the applicability check on work_mac: missing prerequisite, nothing changed there. The routine is in use (lqi.11-mac-3, lqi.17-mac-1)."
---

## For you
A written routine, which you approve before anyone follows it, for two recurring jobs on the work Mac. (1) Mac-specific work in docket, dotfiles and skills gets tested and run on the Mac, not just in hosted CI. (2) Fixes made in this machine's skills and dotfiles that also apply on the Mac get carried into the separate repos the Mac uses for those two, without overwriting what is specific to work there.

## Why now
The Mac slices (docket-lqi) are mostly merged but have been checked mainly by the hosted Mac CI job. Owner steps aimed at the Mac kept assuming setup that isn't there. On 2026-12-17 Mac checks were assigned ad hoc to the Mac docket coordinator (a note on docket-lqi.5). The one-time adoption (docket-e7x) dropped its later slices on 2026-12-15, and nothing replaced them with a routine for keeping the Mac's skills and dotfiles repos current.

## Touches
A spec section, likely in docs/specs/macos.md or a dispatch doc in skills, covering: which machine runs which repo and who coordinates there; how a Mac check is requested, run and reported back (and what evidence returns to this PC); how this PC learns about a Mac result without the owner relaying it; how an upstream skills or dotfiles fix is chosen, ported to the Mac's repo as a pull request there, and recorded; and the one-coordinator-per-repo rule across machines (see the 2026-12-16 owner-chat discussion: approvals and Go marks live per clone and do not sync, decision 42).

## Leaves alone
The Mac's work-specific content. Its foreman repos (decision docket-q-954f00582d83671d). Nothing is installed or changed on the Mac as part of writing the routine. Per docket-e7x, no work repo names, account names, hosts or paths go into this public repo.

## How to check
The owner reads the routine and approves it. Then a dry run on one real case: one Mac-specific docket check (for example docket-lqi.14) and one skills or dotfiles fix ported to the Mac repo, with each step traceable from this PC's records.

## Risk or cost
Two coordinators on one repo can approve or build the same ticket and clash in git. The routine has to say who owns each repo per machine. Porting fixes by hand drifts unless each port is recorded.

## Visual change
No

## Notes
- 2026-12-16 user: 2026-12-17: owner approved the routine (docket-q-e713483e7be049a9) at draft revision 01aac8fa. Dry run attempt docket-9db-watch-1: requested; upstream SHA d04e9625fa3cab186369748b4a7f6b909fc1b1c9; command cargo test --locked -p docket-platform --features window --lib mac_watch::tests::edits_during_read_rename_removal_and_recreation_rearm_each_source -- --exact; expect exit 0 and exactly 1 passed; route check sent to work_mac/t7.
- 2026-12-16 user: 2026-12-17: docket-9db-watch-1 route confirmed (ack received from work_mac). Request sent at upstream SHA ae26861516cef16de0510fc1a3493e22f52cee38 (integration tip; supersedes the SHA in the earlier note). State: requested.
- 2026-12-16 user: 2026-12-17: docket-9db-watch-1 reported: SHA ae26861516cef16de0510fc1a3493e22f52cee38, pass, 1 passed (exit 0). Acknowledged. Next: dry run step 3, pick one skills or dotfiles fix to port.
- 2026-12-16 user: 2026-12-17: port candidate docket-9db-port-1: skills sk-ap4, merged 8945facaa29b9d6bf3d70e113160978c0d0f917b (skills pull request 143); check: cd skills/dispatch/scripts && python3 -m unittest test_launch.LaunchTest.test_go_checks_provider_before_prepare (missing before at 1d7e40d, OK after). Asked the owner to select it.
- 2026-12-16 user: 2026-12-17: owner selected port docket-9db-port-1 (sk-ap4, docket-q-9d8657f631802017). Needs the Mac's skills agent; filing the owner step to start it.
- 2026-12-16 user: 2026-12-17: Mac skills agent started by the owner; route check for docket-9db-port-1 sent.
- 2026-12-16 user: 2026-12-17: Mac skills agent acknowledged docket-9db-port-1; port request sent. State: requested.
- 2026-12-16 user: 2026-12-17: docket-9db-port-1 acknowledged by the Mac skills agent at 8945facaa29b9d6bf3d70e113160978c0d0f917b. State: running.
- 2026-12-17 user: 2026-12-17 correction: docket-9db-watch-1 was requested and run at ae26861516cef16de0510fc1a3493e22f52cee38 (PASS, 1 passed), not d04e9625fa3cab186369748b4a7f6b909fc1b1c9; no run happened at d04e9625 under that ID.
