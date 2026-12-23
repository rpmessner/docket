---
id: docket-e7x.4
title: "Mac updater cannot build under launchd (cargo not on PATH), logs no reason, and enroll accepts the desktop's name as alias"
type: bug
status: closed
priority: 0
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #537 as 6c7c311cc36e6c1a43278c9a8ed276b53b00b643"
stage: "end"
---

## For you
The Mac's scheduled updater can build a new docket by itself, and when a build fails its log says why. Enrolling also stops you giving the Mac the desktop's own name as its alias.

## Why now
2026-12-21: after you updated work_mac to main by hand and enrolled it again, its first check-in was accepted here (generation 65, revision ebdd0dab), but it reports stage "failed", error "build". Read-only findings from the Mac checks session:
- The LaunchAgent runs with launchd's default PATH (`/usr/bin:/bin:/usr/sbin:/sbin`). The updater's build step on macOS runs `cargo install` through `scripts/mac/install.py`, and cargo is not on that PATH. `hc` is passed as an absolute path since docket-e7x.2; nothing does the same for cargo. This cause is inferred, not proven, because of the next point.
- The build failure is caught and only its stage is recorded; `schedule.err.log` has no line for it.
- The enroll prompt "Alias for this machine in desktop check-ins" was answered with "desktop", the pinned desktop's name, so the Mac is registered here under the alias "desktop".

## Touches
`scripts/` updater and enrollment code (protected paths; the owner approves the pull request): find cargo at enroll or install time and record its absolute path, or set PATH in the plist, the way `hc` is handled; print a failed build's error to the updater's stderr log; refuse an alias equal to the pinned desktop's name, with a message that says the alias names this machine. The prompt's wording may change to say so.

## Leaves alone
What the updater is allowed to fetch, build and replace; the check-in wire format.

## How to check
With made-up data in the Mac check script's scratch home: a scheduled run under launchd's default PATH finds cargo and reaches the build; a deliberately failing build leaves its error text in the log and still reports stage "failed"; enrolling with the desktop's name as alias is refused. Then an owner step on work_mac to revoke and enroll again as `work_mac`, and this desktop's check-in list shows `work_mac` building or current, with the stale "desktop" entry gone or explained.

## Risk or cost
Medium: the updater builds and installs code unattended; the change must not widen what it runs.

## Visual change
No

## Notes
- 2026-12-21 user: [instruction 678734a8d023] From owner chat, 2026-12-21 15:30 EST. The owner, about the Mac update tickets (docket-nwi.35 and this one): "can we push those up to the front of hte line". Asked: put docket-nwi.35 and docket-e7x.4 at the front of the slot line, as you did for docket-1ph.9 and docket-ys4. Order between the two: docket-nwi.35 first, because once this ticket fixes the Mac build the updater installs unattended with no check on the skills, dotfiles and foreman beside it; say so if you see a reason to order them the other way. Instruction ea968adfe8e6 on docket-nwi.35 asked the same for that ticket. Constraints: no question on either while it waits for a slot (docket-nwi.36); change nothing on work_mac.
- 2026-12-21 user: [instruction 678734a8d023 seen] read the instruction note on docket-e7x.4
- 2026-12-21 user: [instruction 678734a8d023 acting] priority set to 0; brief already written
- 2026-12-21 user: [instruction 678734a8d023 done] docket-nwi.35 started first in t5wy, docket-e7x.4 started in t5xc, both at priority 0 on their grants
- 2026-12-21 user: [instruction f819a785608b stop round 1 terminal t5xc] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction f819a785608b acting] checking t5xc
- 2026-12-21 user: [instruction f819a785608b paused] t5xc state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction f819a785608b done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 587bdc1ff33d] resume docket-e7x.4
- 2026-12-22 user: [instruction 587bdc1ff33d acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 587bdc1ff33d done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: 2026-12-22 coordinator t5cg: the owner accepted bundling the updater PATH fix with docket-e7x.7 (refuse a target that does not descend from the installed revision; report a hand install) as one job and one pull request (Mac card sk-q-f2ef2c2d40982b3d, relayed and verified by mac/t28). The build's pi had exited during the stop; the terminal is stopped and resume waits for a slot. Its two gate failures were the 2026-12-21 process limit errors. When resumed it gets docket-e7x.7's scope as a round.
- 2026-12-22 user: [instruction fe6904a4bee3] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction fe6904a4bee3 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction fe6904a4bee3 done] resumed in t6fq on its slot grant; bundled e7x.7 scope sent; pi working
- 2026-12-22 user: 2026-12-22 coordinator t5cg: mac/t28 check at 8b093680: check_updater PASS (test_enrollment 10 OK; updater_checks 10 named tests OK incl. default-PATH Cargo, ancestor refused after re-review, descendant accepted, unreadable history refused, hand install reported once); build_cli PASS; cargo under launchd PATH ok. Full check.sh stopped at 'Build the window' on the e7x.6 linker limit (branch lacks 585edeb1). Live LaunchAgent, plist, enrollment and CLI unchanged.
