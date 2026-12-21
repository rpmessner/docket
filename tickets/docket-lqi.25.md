---
id: docket-lqi.25
title: "work_mac window says Herdr is unavailable when its replies are just slow"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 309 (owner merged); installed and relaunched on the desktop at 22dd73b3."
---

## For you
On work_mac, Docket's window shows your coordinators and their Focus buttons whenever Herdr is running. Today (at 1f3b796e), after a clean coordinator replacement, the window says Herdr is unavailable for every project on repeated refreshes, while `docket coordinator` on the command line finds the new coordinator.

## Why now
Reported by work_mac's docket session on 2026-12-17. Its measurements: five CLI probes in a clean app-like environment took 211 to 247 ms each; the core Herdr snapshot has a single 250 ms deadline; and each local `get` also runs a separate passive macOS server status probe. So the window's read likely exceeds the deadline on the Mac (more terminals, or timer delays in the background), and a late read is reported as Herdr being down. Suspected, not proven.

## Touches
The Herdr snapshot deadline and the per-terminal reads in the window (core `herdr` snapshot, the Mac server status probe from pull request 296). Reproduce first with a fake hc whose replies take about 240 ms per call and a dozen terminals; show the window reading unavailable. Then: one status probe per snapshot rather than per get, a deadline sized for the whole snapshot (or per call), and a slow read reported as slow or retried rather than "Herdr unavailable".

## Leaves alone
Routing rules and the far-machine lookup (docket-v2q.4).

## How to check
- The slow fake hc reproduction shows Herdr unavailable before and the live coordinators after.
- A truly stopped Herdr still reads unavailable.
- On work_mac (via the Mac routine, owner OK for install), the window shows the coordinators after a coordinator replacement.

## Risk or cost
A longer deadline delays the window's refresh when Herdr really is down; keep it bounded. Medium.

## Visual change
No

## Notes
- 2026-12-17 user: 2026-12-17 work_mac (t28): CLI affected too: docket capacity --json returned running=null ('running count unknown') 3/3 at ~0.30 s with 23 live local terminals; another coordinator's go-state reports 'Terminals were not read'. The same hc ls + 23 gets take 182-200 ms without docket; a server status before every call pushes it past 250 ms. t28 offers to retest capacity on a reviewed build.
- 2026-12-17 user: 2026-12-17 docket-lqi.25-check-1 on work_mac (read-only, debug build of 86a19769, 23 live local terminals): capacity --json running=5 available 5/5 in the docket checkout (591-616 ms after first launch) and 5/5 in a second checkout where the installed build failed 3/3 (420-869 ms); coordinator --json found the global and all 3 repo coordinators 3/3 (444-458 ms). Window not checked.
- 2026-12-17 user: 2026-12-17 docket-lqi.25-mac-1 on work_mac at 86a19769 (warnings denied): builds, platform and core pass; CLI remote/stalled and one window test fail in parallel runs from macOS first-launch delay of freshly written fake hc scripts (worse on main 1f3b796e, same failing set); with --test-threads=1 remote 26/26 and stalled 18/18 twice; stale_claim_go 5/5 alone. Accepted as the Mac check: no failure is caused by this PR. Test reliability filed separately.
- 2026-12-17 user: 2026-12-17 docket-lqi.25-install-1 on work_mac: installed 22dd73b3 (signature valid) with the owner's OK; the owner reopened the window; capacity gave a running count 12/12; Go marks drained (the five failed ones are building, a sixth delivered); the window finds all 3 coordinators and 'Herdr is unavailable' is gone.
