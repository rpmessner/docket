---
id: docket-nwi.35
title: "A docket release can reach a machine before its launcher and guard hook understand it"
type: feature
status: closed
priority: 0
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-21
close_reason: "Merged as pull request 507: docket contract --json publishes consumer contract v1, and installs and scheduled updates refuse, naming the consumer, when the launcher or guard hook is behind. Rollout: the skills and dotfiles coordinators ship the consumer declarations; the install receipt waits until both are installed."
stage: "end"
---

## For you
A docket release that changes what its consumers read (a new pickup value, a new settings key, a changed JSON shape) cannot go live on a machine whose dispatch launcher or guard hook does not understand it yet: the install says so first, or the old value keeps working for one release.

## Why now
2026-12-21, on the Mac: docket 87e8c8a9 reported pickup `granted` and that machine's launcher accepted only `unclaimed`, so 8 grants expired and a project stood nearly idle. The same morning the docket shell guard there refused every docket command because the hook did not know new project settings keys, which stopped every coordinator on that machine until a dotfiles fix merged. Both were docket changes that reached a machine before the things that read docket did.

## Touches
A small, versioned statement in docket of what consumers must understand (pickup values, the settings keys `docket guard paths --json` reports, the JSON fields the launcher reads), a way for a consumer to declare which version it understands, and a check at install or first run that compares them and warns or refuses with the name of what is behind. Where a value is replaced, the old one keeps working for one release.

## Leaves alone
The launcher and the guard hooks themselves, which live in the skills and dotfiles repos; the slot rules; the approval rules.

## How to check
Install a docket whose contract version is newer than the one the local launcher declares: the install, or the first `docket ready --go`, says which consumer is behind and what it must learn, and the window shows it. With matching versions nothing is said. A test changes a pickup value without raising the contract version and fails.

## Risk or cost
Medium. It adds a version to keep honest; a contract that drifts from the code is worse than none, so the test above is the point of it. The first cut may need changes in skills and dotfiles to declare their version, which their coordinators file.

## Visual change
No

## Details
Reported from an owner chat on the Mac at the owner's request. Existing pieces to build on: the dispatch skill's `hc-contract.py` pins the Herdr version it was checked against, and `docket guard paths --json` already tells the hook what to protect.

## Notes
- 2026-12-21 user: Owner, 2026-12-21 about 15:20 EST, in the desktop owner chat, after asking whether updating docket on the Mac also updates its skills and dotfiles: "that's a serious problem, w/o dotfiles/skills updates the docket changes alone will just break things". Findings he was answering (read-only from the desktop at 14:50 EST): (1) the Mac's scheduled updater passes an empty component set (NoopComponents in scripts/updater_schedule.py), so it builds and stages docket only; (2) the Mac's skills and dotfiles checkouts are separate forks under another account and share no commits with the desktop's, so they move only when a coordinator there ports a change by hand; (3) the updater already has Waiting for fork and Waiting for hook update states, but the scheduled job has nothing that raises them; (4) both Mac checkouts had uncommitted files at that time (67 and 29). Owner-chat reading, for scope: this ticket's contract check would stop a docket install the Mac's launcher and hooks cannot read, which is the breakage he means. It does not bring the forks forward. Say in the plan whether the answer to that is in this ticket (the updater holds in Waiting for fork or Waiting for hook update and names what must be ported, and the desktop window shows it) or a separate one for a routine port after each desktop install.
- 2026-12-21 user: [instruction ea968adfe8e6] From owner chat, 2026-12-21 15:20 EST. The owner on this gap: "that is a serious problem, w/o dotfiles/skills updates the docket changes alone will just break things" (exact words are in the ticket note added now). Asked: treat this ticket as urgent and start it ahead of other new docket starts; it is at about place 14 in the slot line. The note also asks the plan to say how the Mac forks of skills and dotfiles are brought forward, since the contract check only stops a bad install. Constraints: do not file a question on it while it waits for a slot (docket-nwi.36); change nothing on work_mac; its launcher and hook halves belong to the skills and dotfiles coordinators.
- 2026-12-21 user: [instruction ea968adfe8e6 seen] read the instruction and owner note on docket-nwi.35
- 2026-12-21 user: [instruction ea968adfe8e6 acting] priority set to 0; brief being prepared
- 2026-12-21 user: Owner, 2026-12-21 about 15:25 EST, right after the note above: "we'll alos need foreman when that goes live". Owner-chat reading: once the new foreman runner is live, it is a fourth thing that must move with docket on the Mac, alongside skills and dotfiles, so the contract check and whatever brings the Mac forward must cover foreman too. Not confirmed with him: whether "that" means the foreman runner going live or this check going live; either way foreman belongs in the list of consumers. The Mac has no foreman checkout that owner chat has seen.
- 2026-12-21 user: [instruction ea968adfe8e6 done] priority 0; build started on its grant in
- 2026-12-21 user: Coordinator 16:35: gate queue cleared for this ticket per the owner's order: docket-nwi.40, nwi.42, 2tn and nwi.30 asked to stop their queued (not started) gates until this gate starts; docket-ys4 (also urgent) still competes; docket-e7x.4 holds the slot now. When this gate starts, tell t5y4, t5yq, t3s4, t5tw to rerun theirs.
