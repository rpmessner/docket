---
id: docket-raf
title: "Step hid 'update the Mac first' in its sentence -> docket step create refuses a precondition with nothing to run"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["lesson"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #538 as bf16618737decd180711be802463bc52833fccb5"
stage: "end"
---

## For you
A step that needs you to do something first (update a machine, install something) cannot be filed with that hidden in its sentence: docket refuses it and tells the agent to give the precondition as its own action with its command.

## How to check
check: `docket step create` refusal (and so `ask.py step` and `closeout.py retire --keep --step`, which call it), in docket's step creation
blocks: `docket step create --ticket docket-5de --machine work_mac --instruction 'On work_mac with docket updated, look at the top bar: repo requests are one menu button and no label is cut off.'` with no `--action`: the instruction names a precondition ("with docket updated") and the step carries nothing to run. Refusal text: "This step asks the owner to update something first. Give that as its own --action with --run (another machine) or --copy (this machine), or say in the instruction that nothing needs updating."
passes: `docket step create --ticket app-1 --instruction 'Open Filters and choose Saved. You should see your last search.'` (nothing to run, no precondition), and the same work_mac step with `--action 'Update docket on work_mac' --run 'scripts/mac/install.sh' --expect 'docket --version shows the new revision'` first.
Build state: filed.

A unit test plants the blocked instruction and the two passing ones.

## Visual change
No

## Details
Lesson, 2026-12-21. The coordinator (t5cg) filed docket-s-410fba297f3150c5 and docket-s-e0637aaff6630f16 as "On work_mac with docket updated, ..." with no actions. The owner did not know how to update the Mac, and it could not update itself (docket-e7x.3). Owner, through owner chat: "we lost our copy buttons in the your steps cards, or at least agents aren't posting them that way". The window still draws Copy for a step's copy field and each action's run; none of the 10 docket steps filed that day carried either.

What made the wrong move look right: `retire --keep --step` takes one line, and the skills say a step with nothing to run needs no `--copy` or `--run`. The check they describe was about the thing to look at, and missed the thing to do first.

Sized to this incident: an instruction whose opening clause is a precondition with "updated", "installed" or "upgraded" (after "with", "after" or "once") and no action, copy or run on the step. Widen only on a second case.

Second case in the same instruction, not covered by this check: a step filed at 00:21 put the prompt to paste in a note instead of a copy field.

## Notes
- 2026-12-21 docket: Backlog: Created without an approved epic
- 2026-12-21 user: [instruction b84dcdda292e stop round 1 terminal t68c] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction b84dcdda292e acting] checking t68c
- 2026-12-21 user: [instruction b84dcdda292e paused] t68c state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction b84dcdda292e done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction e71a14a99338] resume docket-raf
- 2026-12-22 user: [instruction e71a14a99338 acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction e71a14a99338 done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction eea4c773fadc] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction eea4c773fadc acting] resuming per owner: no stop hold remains; continuing within slot order
