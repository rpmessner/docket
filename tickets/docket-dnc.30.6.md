---
id: docket-dnc.30.6
title: "Desktop notifications for things waiting on Ryan, behind a platform seam"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: ["docket-dnc.30.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 53. A real notification for that pull request reached Ryan's desktop (daemon history: 'docket · docket | #53 ...') and he approved it from the window. form-engine routes to its own coordinator in his config."
---

## What to build
Ryan, 2026-12-13: "we still don't seem to update w/ PRs in the notification count until I make an interaction in docket; maybe we should make notifications a bit more first class and tie into the os notification system; also I think I'm eventually going to want this on osx so let's make sure we're properly abstracting os integrations".

The window raises a desktop notification when something starts waiting on him (a new question, a pull request to approve), through one notification interface with a Linux implementation now and room for macOS.

## Acceptance
- [ ] A question asked from the command line while the window is open and not focused raises one desktop notification naming the repo and the title
- [ ] A newly opened pull request in a configured repo raises one, within about a minute, with no interaction in the window
- [ ] No duplicates for the same item; nothing for items already waiting at startup beyond one summary
- [ ] Notifications can be turned off in config; failure to notify is logged, never fatal
- [ ] All notification code sits behind one interface with a Linux backend; no other module names a Linux-only API for it
- [ ] Ryan gets a notification on his desktop for a real question while looking at another window

## Notes
- 2026-12-13 user: 2026-12-13: the window config has one coordinator address for every repo, so Ryan's approval of form-engine pull request 7 was sent to the docket coordinator (t1), not form-engine's (t66); forwarded by hand. Add to this ticket: coordinator address per repo (falling back to the global one), used by approval and answer notices.
