---
id: docket-4bo
title: "Remote docket window: one window per machine, over Herdr's machine connections"
type: epic
status: open
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-14
closed: null
close_reason: null
---

## Destination
An approved spec for a docket window on the machine the owner sits at that shows another machine's repos, questions, pull requests and coordinators (first: a work Mac), with one window per machine open side by side. Proposed in chat 2026-12-13; the six destination questions were never recorded or answered until docket-q filed 2026-12-14.

## Notes
- Fact, checked 2026-12-13: Herdr reaches other machines over SSH (hc machine add; hc run, exec and file take --on; herdr-app opens a space with --machine). No machine is added on this computer yet.
- The far machine needs only the docket command line, which builds wherever Rust does. The macOS window (docket-lqi, parked) is needed only for the reverse direction.
- Owner, 2026-12-14: wants dotfiles, skills and docket wrapped up on this machine first, then the work Mac migrated, then Herdr and docket tested over the network.
- Since 2026-12-14 questions, steps and Go marks live in the clone's Git folder on one machine (docket-dnc.38): the remote window must read and write them through the far machine's own docket.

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
