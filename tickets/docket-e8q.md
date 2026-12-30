---
id: docket-e8q
title: "Mac menu bar with the standard docket, Edit and Window menus"
type: feature
status: in_progress
priority: 2
parent: null
blocked_by: ["docket-nm3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: null
close_reason: null
stage: "review"
---

## For you
On the Mac, docket has the standard menu bar: a docket menu (Hide, Quit), Edit (Cut, Copy, Paste, Select All) and Window (Minimize, Close Window), each with its shortcut.

## Why now
docket-nm3 makes the Mac shortcuts work from the keyboard without a menu bar (2026-12-17). A menu bar is a visible change and needs the owner's pick from pictures.

## Touches
`cx.set_menus` on macOS from the same shortcut table docket-nm3 adds.

## Leaves alone
Linux; the shortcuts themselves.

## How to check
Mockups picked by the owner; on the Mac, each menu item works and shows its shortcut.

## Risk or cost
Small; Mac-only. Pictures must come from a Mac.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-21 user: 2026-12-21 coordinator t5cg: work_mac capture at e161db2c saved no pictures. It ran once in dark and stopped on the first menu: 'Another window overlaps the scratch capture; no PNG saved for docket.' Accessibility was fine. Next round (slot asked): log the overlapping window's owner app and layer, no pixels, so the Mac session can say what trips the one-display-crop overlap check; then send it the new head.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: build stopped at the gate: GPUI actions name serde_json::Value in Action::build, which clippy.toml bans with a zero expectation baseline. Owner decision filed as docket-q-4b8febf242d9fe1d on docket-el7.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: owner picked Allow one exception (docket-q-4b8febf242d9fe1d): one scoped lint expectation on one manual Action::build, baseline 0 -> 1; relayed to the build.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: Mac results at b7b07e67 from the mac-checks session (isolated clone, scratch home, made-up data). check.sh --full: 8 steps pass; Core tests fail on the pull-observation lock flake (passes alone 5/5; docket-p9m.19.8) and on the known macOS-only questions test (docket-vra). Menu captures pass: docket (Hide, Quit), Edit (Cut, Copy, Paste, Select All), Window (Minimize, Close Window); PNG sha256 e7accf08…, 97cc9f7f…, 1add60e1… held on the Mac. Rows pressed through accessibility on a scratch window: Minimize, Close Window, Hide, Quit all pass. Observed: after Hide then unhide without clicking the window, Minimize and Close do nothing until the window is clicked (window not key). Not tested: Cut, Copy, Paste, Select All and every keyboard shortcut; these need the owner by hand.
- 2026-12-21 user: [instruction 88744e300b1d stop round 2 terminal t5fy] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 88744e300b1d acting] checking t5fy
- 2026-12-21 user: [instruction 88744e300b1d paused] t5fy state=live status=None held: stop not confirmed
- 2026-12-22 user: mac/t28 rerun at 22a33d9d, screen unlocked: (1) check.sh --full FAIL as reported before (the e7x.6 linker limit and docket-vra; main's forge failure is separate). (2) Hide case PASS: after hide and unhide, Minimize took 581 ms and restored, Close Window 117 ms then exit; plain Close 120 ms, Minimize 594 ms, Quit exits. The earlier Minimize failure came from the locked screen. (3) Menu captures PASS: docket, Edit and Window menus, dark theme, made-up data; rows as expected. The PNGs stay on the Mac. Recorded during the owner stop (instruction 88744e300b1d); nothing acted on.
- 2026-12-22 user: [instruction 88744e300b1d done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction 4aa34fcc5170] resume docket-e8q
- 2026-12-22 user: [instruction 4aa34fcc5170 acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction 4aa34fcc5170 done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction 237537029211] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction 237537029211 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-24 user: [instruction 71b28b12a74a] Answer to the coordinator question of 2026-12-24 about the Mac pictures. The owner has not answered it in chat, but already chose the route in docket-q-91a870eb437931c4 (2026-12-20): "A: work_mac session captures", then sends the pictures back. The Docket, Edit and Window PNGs already exist from the 2026-12-22 rerun at 22a33d9d (made-up data, dark theme) and stayed on the Mac, per the ticket notes. work_mac shows as connected in hc now. Ask the work_mac docket session (work_mac/t28) to send those PNGs back, check their sha256 against its record, and look at each picture for work content before it goes in evidence, because docket is public. If the menu code changed after 22a33d9d, ask for a retake at the current head instead. The owner has not agreed to go ahead with Linux pictures only. If the Mac session cannot be reached or the files are gone, record exactly what failed on this ticket.
- 2026-12-24 user: [instruction 71b28b12a74a acting] checking e8q head vs 22a33d9d, then asking work_mac/t28 for the PNGs
- 2026-12-24 user: 2026-12-24 coordinator t5cg (instruction 71b28b12a74a): menu code unchanged since 22a33d9d on the branch (crates/docket-platform/src/desktop/menu_bar.rs and crates/docket-window/src/menu_bar.rs), so the 2026-12-22 PNGs are still valid. Asking work_mac/t28 for them failed: hc send returned kind=unavailable, 'work_mac is unreachable' (ssh: no route to host). Nothing was sent or received. Retry when hc machine ls shows work_mac back.
- 2026-12-24 user: [instruction 71b28b12a74a paused] work_mac unreachable (hc send: unavailable, no route to host); failure recorded on the ticket; will retry when it is back
- 2026-12-29 user: [instruction 628f3a83cb26] work_mac is reachable again: hc machine ls shows it connected (checked 2026-12-29 09:50 EST, owner logged in). This removes the reason for the hold set 2026-12-28 14:12Z. Lift the hold and retry the paused instruction 71b28b12a74a: ask the work_mac docket session for the 2026-12-22 menu PNGs, or a retake if the menu code has changed. The login still uses a password, so the connection can drop again; fetch the pictures first.
- 2026-12-29 user: [instruction 628f3a83cb26 acting] hc ls shows work_mac connected; work_mac/t28 has finished, so asking the live docket session work_mac/t1c; menu code unchanged from 22a33d9d to the branch head 3dc9439d
- 2026-12-29 user: [instruction 71b28b12a74a seen] lookup 2026-12-29: no ask was sent or received on 2026-12-24 (work_mac unreachable); work_mac connected now; retrying
- 2026-12-29 user: [instruction 71b28b12a74a acting] asking work_mac/t1c for the 2026-12-22 menu PNGs; menu code unchanged since 22a33d9d
- 2026-12-29 user: [instruction 71b28b12a74a done] work_mac/t1c 2026-12-29: the 22a33d9d files are gone; the 7729493c retake (dark, made-up data, reviewed on the Mac) is already in builds/docket-e8q/evidence and its sha256s match (be5e67d4, d6acab6e, 4c777f46). Menu code identical at 22a33d9d, 7729493c and 3dc9439d. Publishing still needs a retake at the merged head.
- 2026-12-29 user: [instruction 628f3a83cb26 done] hold lifted; work_mac asked via t1c; pictures confirmed (see 71b28b12a74a)
