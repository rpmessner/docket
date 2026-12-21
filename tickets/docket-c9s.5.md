---
id: docket-c9s.5
title: "Docket's Herdr reads start a Herdr core when none is running"
type: bug
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-21
close_reason: "Merged as pull request 482: background Herdr reads never start a server; gate exit 0 at 6dffea2f; Mac check at that head passes except the known macOS-only questions test (docket-vra)."
stage: "end"
---

## For you
Opening docket where no Herdr is running doesn't start one behind your back; docket shows Herdr as offline instead.

## Why now
docket-39o's scratch window test on 2026-12-20 left three herdr-core processes running in its scratch runtimes. On Linux the window's startup reads (hc ls in docket-core's herdr.rs, hc machine ls in the window's machines transport) call hc without the passive preflight macOS uses, and plain hc calls autostart a core when none is listening. Docket may read Herdr and must work without it.

## Touches
docket's hc client on Linux: a passive check before any hc read, as on macOS, so no read starts a core.

## Leaves alone
What docket reads when Herdr is running, and Herdr itself.

## How to check
With no core listening in the window's runtime, opening the window and running docket's Herdr reads starts no herdr-core process, and the footer shows Herdr offline; with a core running, reads are unchanged.

## Risk or cost
Small.

## Visual change
No

## Notes
- 2026-12-20 user: 2026-12-20 coordinator: upstream follow-up for Herdr, not filed (outward-facing, owner's call): hc 0.1.23 'hc server status' may start a core (crates/herdr-core/src/platform/unix.rs, status_may_start_core() returns true), and hc has no no-autostart flag. docket's passive socket check leaves a tiny race if the listener dies between the probe and hc connecting; a native no-autostart flag would close it.
- 2026-12-20 user: 2026-12-20 coordinator: Herdr issue herdrdev/herdr-core#293 reports that a plain connect to the core socket can succeed while the core is dead (the holder keeps the socket). If so, the socket preflight would let hc run and autostart a core. When this ticket's conflict round runs, check that case with a scratch core: kill the core, keep the holder, and confirm whether the probe still accepts.
- 2026-12-20 user: 2026-12-20 owner via owner-chat: no upstream asks to Herdr. The gap where the server dies between docket's listening check and hc connecting is closed on our side if possible in the conflict round; otherwise recorded here as an accepted small gap. The held-socket case from Herdr issue 293 (connect accepts while the core is dead) must be tested and, if real, handled on our side too.
