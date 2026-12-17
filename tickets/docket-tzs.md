---
id: docket-tzs
title: "Spec: bootstrapping docket on a new machine (install, pairing, updates)"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-fk5","docket-hp6","docket-jm4","docket-lqi"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Spec merged: pull request 303 and the follow-up 317 (paired skills and dotfiles updates, relaunch only on the owner's click)."
---

## For you
A spec, for your approval before anything is built, for how a new machine gets docket: one documented route that takes a fresh Mac (or Linux box) to a working docket window, CLI, Herdr link and coordinator launcher, and keeps them updated afterwards. Today each machine is bootstrapped by hand: work_mac was set up by an agent session reading scripts, and my_mac's coordinator could not find how to install Docket.app at all.

## Why now
Owner, 2026-12-17, from my_mac, after being given `scripts/mac/install.sh` to paste: "that seemmms like a hack to get bootstrapped, but it should probably get thought out a bit more". my_mac is the second Mac in a week. Version skew between pieces already broke Start coordinator on work_mac (docket-fk5: the window was newer than the coordinator-start it launches).

## Touches
The spec answers, at least:
- Where the build comes from: built from a checkout on each machine (today: `scripts/mac/install.sh` on the working branch, not main), or a prebuilt release from CI (the macOS job exists, docket-lqi.20).
- The single entry point a person or agent runs: a dotfiles task (the docket-lqi epic already names `task docket:install`), a docket subcommand, or the script. Discoverable from the README.
- What comes with docket and what it depends on: Herdr/hc, gh, git, Rust if building; coordinator-start and the skills it reads; which of these each machine must have.
- Machine pairing: Herdr machine entries in both directions, ssh keys, which machine runs which repos (mac-routine decision 1, docket-jm4, docket-hp6).
- Updating: how the CLI, the app and the launcher stay at matching versions, and what the window says when they don't (docket-fk5).
- Personal versus work machines: what may be installed or changed by an agent on each (work_mac rules from docket-e7x).
- Removal: how to uninstall cleanly.

## Leaves alone
No building until the spec is approved. The current install script keeps working while the spec is written. Repo adoption on each machine is covered by docket-jm4 and docket-hp6.

## How to check
The owner approves the spec. Then a dry run on my_mac: following only the README, a fresh agent session installs docket, links to the desktop and opens the desktop's docket in the machine switch, with no help from the chat.

## Risk or cost
Touches three repos (docket, dotfiles, skills), so it needs their coordinators. Prebuilt releases would mean signing and publishing; building on each machine needs Rust and Xcode tools there.

## Visual change
No

## Notes
- 2026-12-17 user: [instruction 04cdffbb65f8] Owner (owner-chat, 2026-12-17, from my_mac): "we also need to figure out a process for autmoatically updating the docket ui here when you make changes to the app there". Scope addition for the tzs spec's Updating section: when a docket change merges and installs on the desktop, every other machine that runs the docket window (my_mac, work_mac) gets the same version automatically, with the window relaunched like the desktop's own post-merge install, and no owner step. The spec must say what triggers it (merge, install receipt, a poll from the other machine), which side runs the build or fetches a release, how it respects the work_mac rules, how a failed update is reported back to the desktop, and how the far tab shows that the two machines run different versions.
- 2026-12-17 user: [instruction f960114c3a07] Owner (owner-chat, 2026-12-17), after being told work_mac is already covered by the spec automatic updates: "probably any skills/dotfiles changes that pari w/ docket too". Scope change for PR 303 (docs/specs/bootstrap.md): the spec currently says "Skills updates remain separate". The owner wants skills and dotfiles changes that pair with a docket change (the launcher coordinator-start, the skills it reads, dotfiles tasks or prerequisites a docket revision needs) to reach my_mac and work_mac automatically along with that docket revision, so the three never skew (the docket-fk5 failure). Open points for the spec, to put to the owner as one question round: what counts as paired (declared by the docket revision, or everything merged in skills/dotfiles); whether unpaired skills/dotfiles changes also follow; how this fits work_mac, which runs owner-reviewed forks of skills and dotfiles (decision: fork updates go through owner-reviewed fork PRs) and where no desktop agent writes; whether dotfiles changes that touch shell or config symlinks are in scope or only docket-related tasks. Spec change only; needs the skills and dotfiles coordinators. PR 303 should not merge with the old "remain separate" line unless the owner decides so.
- 2026-12-17 user: 2026-12-17: owner Approved pull request 303 at its old head after instruction f960114c3a07. Not merged: the base has moved (regate queued, so the head changes), and the spec still says skills updates remain separate. It gets updated for the paired skills and dotfiles round first and comes back for a fresh Approve.
