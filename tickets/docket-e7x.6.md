---
id: docket-e7x.6
title: "Mac debug test builds fail: the window test binary's unwind section is over the macOS linker's 16 MB limit"
type: bug
status: closed
priority: 1
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #535 as a71809e3abaaa0b721319b7fe7cca6b682ed776a"
stage: "end"
---

## For you
The full Mac check builds and runs the window tests again. Today two of its steps fail on `main` before running any test.

## Why now
2026-12-21, the work_mac checks session, `scripts/mac/check.sh --full` on origin/main 29730edb in an isolated HOME: "Compile workspace tests without opening a window" and "Window tests" both fail on a linker warning for the `docket-window` lib test binary, `ld: __eh_frame section too large (max 16MB) to encode dwarf unwind offsets in compact unwind table` (`#[warn(linker_messages)]`), which `build.warnings` turns into an error. The Platform and Herdr steps were skipped as a result. At b7b07e67 the same toolchain had no such warning, so the debug test binary has grown past ld64's limit. On the docket-e8q branch (macOS menus) the `docket-cli` debug binary crosses it too. Linux is unaffected.

## Touches
How the macOS debug and test builds link (debug info level, unwind table mode or linker flags for the Apple target), wherever the workspace sets them.

## Leaves alone
Release builds, Linux builds, and the rule that warnings fail the build: do not allow `linker_messages` warnings in general.

## How to check
On work_mac, through the checks session: `scripts/mac/check.sh --full` at the fixed head reaches and passes "Compile workspace tests without opening a window" and "Window tests", with no `__eh_frame` warning, and the docket-e8q branch rebuilt on it links its `docket-cli` debug binary cleanly. On Linux the gate still passes.

## Risk or cost
Small to medium. If the fix is in a protected file (for example a cargo config or lint table), it needs the owner's approval on the pull request.

## Visual change
No

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg, for docket-q-d4adc48d7aa596c4: the build measured the Linux docket-window lib test binary's .eh_frame at 12.9 MB with opt-level 0 and 6.7 MB with opt-level 1 (48.6% smaller), set only through CARGO_PROFILE_DEV_OPT_LEVEL=1. A macOS object probe shrank the same way. The real proof is a native Mac link by the checks session.
- 2026-12-21 user: [instruction 716aac7938bc stop round 1 terminal t68r] Owner (2026-12-21 21:02 UTC, owner-chat): pause all build sessions, "Stop everything". Interrupt this build where it stands; do not continue, send back, relaunch or launch anything new in this repo until the owner says to resume. Desktop load average is 48 and the Omarchy menus have stopped responding.
- 2026-12-21 user: [instruction 716aac7938bc acting] checking t68r
- 2026-12-21 user: [instruction 716aac7938bc paused] t68r state=live status=None held: stop not confirmed
- 2026-12-22 user: [instruction 716aac7938bc done] lookup 2026-12-22: build , not running a gate; held since the stop
- 2026-12-22 user: [instruction ff5a5218a5cb] resume docket-e7x.6
- 2026-12-22 user: [instruction ff5a5218a5cb acting] owner accepted resume question docket-q-488650b091db8ff1
- 2026-12-22 user: [instruction ff5a5218a5cb done] owner accepted docket-q-488650b091db8ff1 on 2026-12-22; stop completed; builds resume one at a time on slot grants
- 2026-12-22 user: [instruction ee7f200e0253] Owner (2026-12-22, owner-chat): "resume". Lift the hold placed for the 2026-12-21 21:02 "Stop everything" pause and carry on with this build from where it stopped (resume, or relaunch if its session is gone), within the normal build limit and slot order. The owner did not lower the limit. Watch desktop load: the pause was for load 48 and fork failures.
- 2026-12-22 user: [instruction ee7f200e0253 acting] resuming per owner: no stop hold remains; continuing within slot order
- 2026-12-22 user: [instruction ee7f200e0253 done] resumed in t6gj on its slot grant; continuation sent
- 2026-12-22 user: 2026-12-22 coordinator t5cg: mac/t28 check at 585edeb1: check.sh --full exit 1 only on docket-vra (question_list_uses_the_validated_ticket_snapshot); no __eh_frame or linker_messages lines; window build, workspace test compile and offscreen window tests PASS; 1922 passed, 1 failed. Publish queued.
