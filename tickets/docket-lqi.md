---
id: docket-lqi
title: "The docket window runs on macOS"
type: epic
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-17
close_reason: "All tickets closed"
---

Owner request 2026-12-13: plan getting everything working on macOS, and keep it parked until there is a Mac to run it on. The spec currently lists macOS builds of the window as a non-goal (docs/specs/docket.md); starting this epic means changing that line.

Parked: nothing here is built or verified until the owner can run it on macOS.

## What it will need (to be specced when unparked)
- Build and run: the window crate and its dependencies on macOS; packaging and how it is launched.
- docket-platform: its Linux pieces (desktop, notifications, file watch, window control) each need a macOS counterpart behind the same boundary.
- Herdr: whether hc and the app run there, since coordinator routing, live builds and wake-ups read Herdr. The window must still work without it.
- Paths: config, state and runtime folders follow macOS conventions or stay XDG; decide once.
- Input: Command-key equivalents for the keyboard shortcuts; trackpad two-finger swipe for back and forward (the navigation history of docket-dnc.37.15), using the system gesture so it respects the user's setting; pinch and scroll in the Graph; natural scrolling.
- Look: fonts, title bar and window controls, light and dark appearance, retina captures.
- Notifications through the system's notification centre.
- Workspace placement rules used by builds (silent scratch windows) have no direct equivalent: decide how captures are taken there.
- CI: a macOS build job, and what can be tested without a display.
- dotfiles: installing docket on macOS (task docket:install) and the pruning epic dot-6el's macOS findings.

## Notes
- 2026-12-16 user: [instruction 7469228627c1] Owner (owner-chat, 2026-12-16 22:30): "so nothing is really integrated into docket right now on the mac, so these instructions you keep giving to me make very little sense". Target: owner steps and asks aimed at work_mac (e.g. the now-withdrawn docket-s-929d59c3f82a2f07 'answer the Codex question about installing docket'). Change: stop filing Mac steps that assume docket, Docket.app or a docket-aware session is already set up there. Before any further Mac ask, write down in docket-lqi what is actually installed and wired on work_mac today and what is missing, and phrase asks only in terms of what he can see there. Constraint: no agent changes on work_mac; the owner drives it.
- 2026-12-16 user: [instruction 8b3203a81414] Follow-up to 7469228627c1. Owner (owner-chat, 2026-12-16): "there's one 'demo' project but it's like not really even a project". So work_mac has only a stand-in 'demo' project, not a real repo using docket. Record that in docket-lqi's account of the Mac state, and don't treat it as real Mac integration when planning trials or asks.
- 2026-12-16 user: [instruction 2c3fbdc243c3] Owner (owner-chat, 2026-12-16): "can you open the latest screenshot on the mac desktop and see the visual bug there". Target: the newest screenshot on work_mac's Desktop. Change: ask the Mac docket coordinator (work_mac/t7) to open it on the Mac and report back a written description of the visual bug (screen, what looks wrong, which Docket window/state), then file it here as a bug against the right slice (lqi.5/lqi.14 if it's theirs). Constraints: per the work_mac rule the screenshot itself, paths, user and host details stay on the Mac; only the description comes back. owner-chat cannot send to terminals, so this needs you.
- 2026-12-17 user: 2026-12-17: work_mac installed 1f3b796e (pull request 296, Mac routing) via the paired installer with the owner's OK (docket-q-a824186a5ef85b79); window reopened (docket-lqi.11-install-1).
- 2026-12-17 user: [instruction 408f3c61f233] Owner (owner-chat, 2026-12-17): "i thought we turned off the github osx ci stuff, and it still seems to be spending a lot of credits doing just that". Facts: the automatic triggers were cut (now once per pull request into main), but hosted macOS runs keep being started by hand with gh workflow run macos.yml: 20 workflow_dispatch runs on 2026-12-17 alone (lqi.11 x8, lqi.14, lqi.17, lqi.10, vsi, lqi.24, lqi.5, lqi.8, lqi.25 at 16:35 UTC), several failed or cancelled. Instruction: stop starting hosted macOS runs, effective now, in coordinator work and in build briefs (remove the "tell me which run to start" line from Mac briefs). Mac checks run on the Macs through the far docket coordinator instead. Also stop the per-pull-request trigger: disable the macOS workflow (gh workflow disable) or change it to manual only through a records PR, and tell owner-chat t2ct which was done. Any future hosted Mac run needs the owner to ask for it.
- 2026-12-17 user: 2026-12-17 instruction 408f3c61f233: hosted macOS workflow disabled with gh workflow disable (reversible with gh workflow enable); removal of the file is pull request 313 (docket-lqi.27). No coordinator starts hosted Mac runs; Mac checks go to work_mac's docket session.
- 2026-12-17 user: 2026-12-17 far-coordinator retrial (docket-5fb): Focus on an already-running work_mac coordinator works; a fresh far Start hasn't been exercised yet (all work_mac projects had coordinators). Test on the first work_mac project without one.
