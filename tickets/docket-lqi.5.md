---
id: docket-lqi.5
title: "macOS D: launch Docket.app from the Dock"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-16
close_reason: "Merged as pull requests 269, 273, 277 and 283. The Mac coordinator's run on work_mac passed launch, background, focus after the machine refusal, and reuse; the owner did the Dock reopen by hand (minimize, click the Dock icon) and marked it done."
---

M5. Install the local bundle and the matching CLI. Verify concurrent starts, focus, minimized reopen, session retention and reinstall.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.

## Notes
- 2026-12-16 user: Merged as pull request 269 at 56c085a; the installed app's behaviour on the Mac is the owner's check.
- 2026-12-16 user: Check codes merged as pull request 273 at 81d862c; the Dock launch itself is the owner's check on the Mac.
- 2026-12-16 user: Owner chose A in chat (2026-12-17, answer to docket-q-908fe09c154ba81f): an agent on work_mac may run docket's own Mac scripts and tests in its docket checkout, with made-up demo data, driving only Docket's windows and the terminal for focus; no captures or Mac details leave the machine or enter the public repo; the owner does only what needs his hands (trackpad swipes).
- 2026-12-16 user: Focus trace merged as pull request 277 at 7a59a23; the Mac coordinator runs the check once the owner confirms on its screen.
- 2026-12-16 user: Merged as pull request 283. The Mac coordinator's run passed launch, background, focus and reuse; only reopening from the Dock is unverified (needs a hand: Accessibility stays off).
