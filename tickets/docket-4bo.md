---
id: docket-4bo
title: "Remote docket window: one window per machine, over Herdr's machine connections"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-14
closed: 2026-12-16
close_reason: "All tickets closed"
---

## Destination
An approved spec for a docket window on the machine the owner sits at that shows another machine's repos, questions, pull requests and coordinators (first: a work Mac), with one window per machine open side by side. Proposed in chat 2026-12-13; the six destination questions were never recorded or answered until docket-q filed 2026-12-14.

## Notes
- Fact, checked 2026-12-13: Herdr reaches other machines over SSH (hc machine add; hc run, exec and file take --on; herdr-app opens a space with --machine). No machine is added on this computer yet.
- The far machine needs only the docket command line, which builds wherever Rust does. The macOS window (docket-lqi, parked) is needed only for the reverse direction.
- Owner, 2026-12-14: wants dotfiles, skills and docket wrapped up on this machine first, then the work Mac migrated, then Herdr and docket tested over the network.
- Since 2026-12-14 questions, steps and Go marks live in the clone's Git folder on one machine (docket-dnc.38): the remote window must read and write them through the far machine's own docket.
- 2026-12-14 user: Decision, link drops while the owner is deciding (docket-4bo.4, owner, docket-q-b1c170c06867fe20): A. A typed answer stays as a draft in the window on this machine and survives a dropped link and a restart. An action sent but not confirmed shows "Sent, not confirmed" and is never resent by itself; on return the window reads the far record, shows confirmed if the action is there, otherwise offers Send again. A late confirmation just turns confirmed, with the far time. After hours offline: last snapshot with its age, actions off, drafts kept; refresh first on return, and a question that changed is shown again before submit. Never sent twice: answers, pull request approvals, Go marks, step outcomes, build limits. Every action carries its own id so the far docket refuses a repeat.
- 2026-12-14 user: Decision, far coordinators and the window shape (docket-4bo.7, owner, docket-q-f1f1e34ad90f242f and docket-q-1a1ce4395d842616). Owner words: Herdr and docket run on both machines, with a top-level separation between local and remote docket sessions so you can swap between local and remote workspaces. Confirmed reading: 1) coordinators for far repos run on the far machine, started there through Herdr; 2) one docket window with a top-level switch between Local and each remote machine, as Herdr groups spaces by machine; this replaces the earlier one window per machine side by side; 3) Focus on a far coordinator shows its terminal in this Herdr, in that machine space; 4) when the far Herdr is not running or the link is down, the remote side says not connected since when and offers Retry; the window never starts the far Herdr by itself.
- 2026-12-14 user: Owner decisions 2026-12-14 on the draft spec docs/specs/remote.md (pull request 126, merged): R3/R5 switch at the far left of the top bar, always visible, opens on Local (docket-q-093a04d915b62a91); R11 the remote side may do everything the local window can, including Go, limits, Backlog and Approve (docket-q-48dafb09591d4c08); R7 keep visited machines fresh and show the count on the switch (docket-q-1601096354ca1efa); R14a remote Add stays off at first, setup happens on the machine (docket-q-53a3f1ed8a2dc0b5). R9, R12, R13a, R13b taken as the draft recommends, no objection on the pull request.

## Decisions so far

- Destination (docket-q-e4e5f45593b17cce): window runs where the owner sits; one window per machine; only through Herdr machine connections; full parity; reverse direction out of scope; ends in a spec.
- How a machine is named and shown (docket-4bo.8): --machine NAME from the Herdr machine list; remote windows show the name; per-machine window state.

- What Herdr machine connections give docket (docket-4bo.1): bounded far commands through hc exec --json, far file reads and writes, machine state and far terminal addresses; no file watch and no live byte stream; a lost reply leaves the outcome unknown. Latency unmeasured until a machine is added.

- Which parts of the window assume a local repo (docket-4bo.2): nearly all of it; no existing boundary is serializable; ui state and ui events are not enough. A headless far docket producing snapshots and taking versioned owner actions is needed, and view code that reads files or runs tools moves behind it.

- How the window talks to the far docket (docket-4bo.3): commands only, a snapshot on a timer and after each action, each owner action one command carrying the version reviewed; a change signal only if measured refresh is slow.

- The work Mac as a far machine (docket-4bo.5): work_mac is connected; the docket command line builds on macOS without the window and is installed; a far docket ready takes about 105 ms, a far file read about 7 ms.

## Not yet specified
- How fast the window feels over SSH, and what it caches
- What happens when the link drops while the owner is answering
- How the far machine's files are watched
- Coordinator start and focus on the far machine

## Out of scope
