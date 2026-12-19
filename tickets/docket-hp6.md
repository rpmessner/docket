---
id: docket-hp6
title: "work_mac: stop listing docket as a project there; keep its checkout for Mac checks"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-9db","docket-jm4","docket-lqi"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "work_mac's docket session applied docket-hp6-change-1 with the owner's OK (docket-q-24dc42de6a28b916): docket removed from repos and parked only; session relabelled role=mac-checks; docket absent from ui state and the refreshed project picker. Clone had 11 answered questions and nothing open (docket-hp6-read-1). Mac check scripts use their own config."
---

## For you
The work Mac's docket window no longer lists docket as one of its projects, so nobody can approve, answer or Go docket tickets there by mistake. You see docket's real records only by switching to the desktop in the machine strip. The docket checkout on the work Mac stays, so Mac checks of docket changes still run there.

## Why now
Owner, 2026-12-17, after deciding my_mac won't adopt the docket repo (docket-jm4): "we should probabliy 'unadopt' it on the work mac tbh". Each repo has one home (docs/specs/mac-routine.md, decision 1): the desktop owns docket. Questions, steps, Go marks and approvals belong to the clone they were made in and never sync (decision 42). A docket project listed in the work Mac's window invites decisions that the desktop never sees.

## Touches
Read on 2026-12-17 through Herdr (nothing changed): the work Mac's ~/.config/docket/config.toml lists the docket checkout in `repos` and in `parked`. Changes:
- Remove the docket checkout from `repos` and `parked` in that config.
- Decide what the docket session there (work_mac/t7, currently labelled role=coordinator in that checkout) becomes. The mac-routine says it runs requested checks only. Options: a label that isn't role=coordinator, so docket and the window don't treat it as the repo's coordinator; or leave the label and rely on the routine.
- Check that the Mac check scripts (scripts/mac/*) don't need the checkout to be a listed project.
- Clear any records left in that clone's local store (.git/docket) only after the owner has seen them.
The owner drives the work Mac. The desktop coordinator sends the exact change to the docket session there or to the owner, per the mac-routine; no agent from the desktop edits the work Mac directly.

## Leaves alone
The work Mac's skills, dotfiles and work projects, and their entries in that config. The docket checkout and its working branch. The desktop's docket records.

## How to check
On the work Mac, the docket window's project picker shows no docket project. `docket ui state` there lists no docket checkout under repos. The machine switch still reaches the desktop's docket. A requested Mac check (for example docket-lqi.14's) still runs in the checkout and reports back.

## Risk or cost
Approvals or answers recorded only in the work Mac's clone would become invisible; list them first. If the Mac check scripts assume a listed project, they need a small change first.

## Visual change
No

## Notes
- 2026-12-17 user: 2026-12-17: checked scripts/mac: launch.py and run.py write their own isolated config (demo repo), so Mac checks don't need docket listed. Sent read-only request docket-hp6-read-1 to work_mac/t7 for records left in that clone.
- 2026-12-17 user: 2026-12-17: docket-hp6-read-1 from work_mac: 11 questions, all answered, none open; 0 open steps, 0 holds, 0 Go marks. Nothing open is stranded there.
