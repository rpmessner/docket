---
id: docket-dnc.30.5
title: "Pull requests list goes stale: a new pull request did not appear, a merged one stayed"
type: bug
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 50, approved by Ryan from the window running that build; list, Approve prompt and button states fixed with before/after captures in the pull request."
---

## What happened
2026-12-13: Ryan opened Pull requests, approved dotfiles 25, the coordinator merged it and opened docket 48. Minutes later the window still listed dotfiles 25 and showed nothing for docket ("48 isn't showing up though"), although he had switched between repos on that screen. Re-entering the screen fetched correctly. Today a fetch happens only at startup, on entering the screen, on Refresh and every four minutes while on it.

## Acceptance
- [ ] Switching repo on the Pull requests screen refetches that repo
- [ ] After an approval is recorded the list refetches; an approved row that has since merged disappears
- [ ] While the window is open, badges for every repo are at most about a minute stale without hammering gh (coalesced, backs off on errors and when offline)
- [ ] The screen shows when the list was last read, and Refresh shows that it is working
- [ ] Ryan opens a new pull request's row within a minute of it being created, without leaving the screen

## Notes
- 2026-12-13 user: 2026-12-13, same session: Ryan clicked Approve on docket 48 and 'clicking approve doesn't seem to register anything'. The log shows three clicks on the Pulls screen recorded as 'click empty space' (at +5 s, +7 s, +11 s after the list loaded) before one registered as 'approved #48' 26 s later. Also nothing on the row confirms an approval the way a question card's receipt does.
- 2026-12-13 user: 2026-12-13 Ryan: hover colour for buttons is too close to the deselected colour, so a click is hard to see. Added to this build: rest, hover, pressed and selected-while-hovered must be distinguishable, from Theme colours.
