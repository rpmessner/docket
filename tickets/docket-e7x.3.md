---
id: docket-e7x.3
title: "Enrolled Macs reject every desktop install while the desktop installs from a branch that is not main"
type: bug
status: in_progress
priority: 2
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: null
close_reason: null
stage: "build"
---

## For you
An enrolled Mac follows the desktop again: it builds what the desktop installed, or its machine tab says plainly why it will not.

## How to check
On work_mac, `~/.local/share/docket/updater/schedule-status.json` stops reading `rejected` and the installed docket reaches the desktop revision. While it cannot follow, the machine tab in the window says the desktop revision is not on main, instead of leaving the owner on an old build with "Enrolled for automatic updates".

## Visual change
No

## Details
Found from owner chat, 2026-12-21 about 11:00 EST. The owner ran `scripts/bootstrap --check` on the Mac, got "Enrolled for automatic updates", and was still on an old version.

- Desktop receipt (`~/.local/share/docket/install-receipt.json`): generation 64, source 87e8c8a9 (merge of pull request 494, 2026-12-21 10:43 EST).
- work_mac `schedule-status.json`: `{"state": "Scheduled", "status": "rejected"}`, rewritten 10:46 EST. `schedule.out.log` and `schedule.err.log` are empty.
- `verify_integration_history` in `scripts/updater_schedule.py` accepts a revision only if it is an ancestor of `refs/heads/main` or `refs/heads/integration` in the pinned source checkout.
- 87e8c8a9 is only on `origin/feat/docket-dnc.37.3-split-desk`. `origin/main` and the Mac local `main` are both 8b9a5d5c from 2026-12-15. So every receipt since the work moved off main is rejected.
- Pull request 416 (make main the work branch again) would put installed revisions back on main. It is open and its approval reads `unrecorded`.
- Two things to decide in the fix: whether merging 416 is the whole answer, and whether the check should read the fetched `origin/main` rather than the local `main` branch, which a fetch never moves.
- docket-e7x.1 (closed) was meant to record why a receipt was rejected; the status file on the Mac carries no reason.

## Notes
- 2026-12-21 docket: Backlog: Epic docket-e7x closed
- 2026-12-21 user: [instruction 4b2cabe9b7d2] From owner chat, 2026-12-21 11:15 EST. Owner merged pull request 416 into main himself at 11:10 EST and reports the remaining pull requests have conflicts. State read at 11:15: (1) main (4b438090) and feat/docket-dnc.37.3-split-desk (87e8c8a9) have diverged: the work branch is 47 commits ahead of main and 30 behind, so today's merges (469, 492, 493, 494) and the desktop's installed revision 87e8c8a9 are not on main, and work_mac's updater still rejects it. (2) He accepted docket-q-60fb2d70a147e9b6 (bring 416 up to the work branch tip) at 11:05 but the window logged notice_failed "terminal status changed" at 11:05:27, so you may not have seen that answer before he merged. (3) Pull requests 488, 482 and 479 still target the old work branch and GitHub reports all three CONFLICTING. (4) The main checkout docket.toml still names work_branch = the old branch. Asked: carry out the follow-up pull request 416 promised (bring the 47 missing commits to main by a pull request, move the main and install checkouts to main, retarget and repair 488, 482, 479, tell running builds to merge main), then confirm work_mac leaves rejected. Constraints: never push main; every merge still needs his Approve at the exact head; change nothing on work_mac.
- 2026-12-21 user: [instruction 4b2cabe9b7d2 acting] read 11:20 EST; main 4b438090, work branch 87e8c8a9; starting with a trial merge of main into the work branch tip
- 2026-12-21 user: 2026-12-21 coordinator t5cg: merged main 9b282791 (pull request 495) into the prepared branch as 9d4e3cab0d9f209c40db39d392e68b9605448bc4; ticket conflicts in docket-1ph.8, docket-krs, docket-xg4.38 took the closed records from main. Running builds use this commit as their integration pin. The build still has to gate it.
