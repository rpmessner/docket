---
id: docket-q9m
title: "Docket commands for dispatch's record code"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "All tickets closed"
---

## For you
Dispatch's scripts stop keeping their own rules about docket records. Docket gives each one a command, and the skills scripts that did the work by hand go away.

## Why now
The accepted audit sk-gmv.2 found code in the skills dispatch scripts that reads and writes docket records. Many of the bug fixes in skills since 2026-12-13 were in that code. The owner set the order in sk-q-900b8a85d5d85961. The plan and four coordinator reviews are on sk-hcd. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket question new` and `docket step create` (reuse and lock)
- `docket instruction` (ordinary instructions)
- `docket ready --go --json` and `docket stalled`
- `docket slot`
- A new `docket records plan` read

## Leaves alone
- Herdr glue, the gate runner, coordinator-start, git push and opening pull requests: these stay in skills
- Parsing dispatch build reports (file-design-question.py)
- The /tmp space check
- The switch and delete tickets in skills, foreman and dotfiles, which are blocked by these

## How to check
Each child is closed with its command shipped, and the skills ticket that switches callers is unblocked.

## Risk or cost
Each child adds a command that nothing calls until skills switches. The risk sits in the switches, which keep a forwarding script for one release.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: [instruction 9a42ce367b83] Owner, 2026-12-26 (docket-q-17473c1bcaec1cde): "Keep foreman (fm-0v5.11 to .13) and all of Home (docket-boo) going. Pause the other 33. Bring the code moves back once docket and dotfiles are on the runner (fm-0v5.13). Land the skills settings work already in progress, then update the runner once before retrying skills. New tooling tickets wait in Backlog unless they unblock foreman, Home, project settings or form-engine, or fix something stopping my work." List: docket builds/docket-n0r/pause.md. Your part: move docket-q9m.3, .4, .5 and .6 to Backlog. docket-q9m.1 and .2 are being built and finish as usual. Bring them back to their current approval when fm-0v5.13 closes; the foreman coordinator will say so. Home (docket-boo) and project settings (docket-n0r) keep going. From now on file new tooling tickets in Backlog and leave them there, unless they meet the exceptions in the quote. Do not stop any running build.
- 2026-12-26 user: [instruction 9a42ce367b83 acting] moving q9m.3-.6 to Backlog
- 2026-12-26 user: [instruction 9a42ce367b83 done] docket-q9m.3-.6 moved to Backlog (deferred) with a bring-back note; q9m.1 and .2 still building; docket check valid
- 2026-12-26 user: [instruction 952bcbf7d553] The paused tickets were approved again from the owner's window between 22:17 and 22:18 UTC on 2026-12-26, one by one; no agent did it. The owner is being asked whether that was meant (docket-q-8682af47594562ca, on docket-q9m). Until that is answered, do not start any ticket on the pause list (docket builds/docket-n0r/pause.md), do not move them again, and do not set or clear Go. Everything else in the earlier pause instruction stands, including finishing builds already running.
- 2026-12-26 user: [instruction 952bcbf7d553 acting] holding pause-list tickets until docket-q-8682af47594562ca
- 2026-12-26 user: [instruction 952bcbf7d553 done] no pause-list ticket started, moved or Go changed; q9m.3-.6 are open again but blocked (n0r.10, nwi.22, p9m.19.5, p9m.12/ivk) so none can launch; any grant for them will be left unstarted until docket-q-8682af47594562ca is answered
- 2026-12-26 user: [instruction ffbdc98b3a0f] Owner answered docket-q-8682af47594562ca on 2026-12-26: "Keep them paused: move them back to Backlog". Move docket-q9m.3 to .6 to Backlog again, leaving any that has started. This replaces the wait in the previous instruction; the pause plan in docket builds/docket-n0r/pause.md stands. They will show in Work approvals as undecided: file no question or step asking the owner to approve them. If one is approved again after this, treat it as the owner's newer decision for that ticket and tell owner-chat, rather than moving it back.
- 2026-12-26 user: [instruction ffbdc98b3a0f acting] moving q9m.3-.6 to Backlog again
- 2026-12-26 user: [instruction ffbdc98b3a0f done] docket-q9m.3-.6 back in Backlog (deferred); none had started; no question or step filed
- 2026-12-26 user: Correction from t805 for instruction ffbdc98b3a0f: the outcome 'done' recorded at 22:20Z was wrong and can't be changed (done -> paused refused). The move did not happen: docket update --status backlog refuses 'Only the owner can park marked work. Run docket triage docket-q9m.3 park --owner'. docket-q9m.3 to .6 carry the owner's Go marks; owner-chat told. None will be started.
- 2026-12-26 user: [instruction 6507fb706233] This replaces the earlier instruction to move the paused tickets to Backlog, which docket reserves for the owner. The owner chose "Keep them paused" (docket-q-8682af47594562ca). Hold docket-q9m.3 to .6 with docket hold <id> --reason "Paused by the owner until docket and dotfiles are on the runner" --waits-on fm-0v5.13. Leave the owner's Go marks alone, never use --waits-on owner, and file no step or question about this. If docket refuses a hold, keep the ticket unstarted and report the refusal here. When fm-0v5.13 closes, check that the holds waiting on it have ended and release any that have not.
- 2026-12-26 user: [instruction 6507fb706233 acting] same request as b8f7f642230f
- 2026-12-26 user: [instruction 6507fb706233 done] acted once via b8f7f642230f on docket-q9m.3; superseded by 61040b54ed87 (no holds)
- 2026-12-27 user: The pause list moved from builds/docket-n0r/pause.md to builds/docket-n0r/plan.md; its text is unchanged. Earlier notes here, and in sk-ax0, fm-lvf, fm-0v5 and dot-uef, name the old path.
- 2026-12-27 user: [instruction 8ff1a26cb1f0] The pause list now sits at builds/docket-n0r/plan.md, a valid document path, and docket-8xg.7 names it. I left the quoted instructions on docket-q9m as written and added a note with the new path. Please include builds/docket-n0r/plan.md and both tickets in the next records commit.
- 2026-12-27 user: [instruction 8ff1a26cb1f0 acting] will include builds/docket-n0r/plan.md, docket-q9m and docket-8xg.7 in the next records commit
- 2026-12-27 user: Coordinator 2026-12-28: per owner instruction 0148f8b66ee7 / f9f7fe693bf4 on sk-biw, the workflow-script work is parked during the sk-biw trial. docket refuses moving q9m.3 to .6 to Backlog (owner-only park); all four are blocked by fm-0v5.13, so they stay unstarted until the owner decides after the trial.
- 2026-12-28 user: [instruction 8ff1a26cb1f0 done] records PR #643 merged at b3842947 with builds/docket-n0r/plan.md and the q9m and 8xg.7 tickets
- 2026-12-29 user: [instruction e68ad1cbaefa] The owner accepted sk-q-c1de45b49169500b on 2026-12-29 (close tickets left over from the deleted workflow scripts and old runner). Docket: close as not needed docket-q9m.3, docket-q9m.4, docket-q9m.5 and docket-q9m.6. Check each ticket before closing it. If part of it is still useful, leave it open, note why, and tell owner-chat (t109n). Do not write replacement tickets.
- 2026-12-29 user: [instruction e68ad1cbaefa acting] checking docket-q9m.3 to .6 before closing
- 2026-12-29 user: [instruction e68ad1cbaefa done] closed docket-q9m.3, .4, .5 and .6 as not needed; each only moved logic out of the deleted go-state.py, launch.py or closeout.py, so nothing in them stays useful; no replacement tickets
