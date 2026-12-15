---
id: docket-u7y
title: "Design pictures: switching options must always change the picture, and pairs must be like for like"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-kln"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-15
close_reason: "Design questions show a grid with one shared Before per change and Pick per option column; the viewer follows; old questions unchanged. Owner picked Grid and confirmed the real-pane layout. Gate 0."
---

## For you
When you compare design options, switching between them always changes what you see, switching back works, and every Before/After pair is the same screen with the same data.

## Why now
Owner, 2026-12-14 (relayed from another session he typed into by mistake), three problems while re-picking designs on the new card:
1. In the picture viewer, clicking the other option's button works, clicking the first option's button to go back does nothing.
2. Every option's gallery opens on an identical Before picture, so switching options looks like nothing happened ("the Compact / Separate line buttons don't change the picture", the same for Stack / Flip).
3. Pairs that are not like for like: for the paired viewer question, "Flip when narrow" paired a rendered capture as Before with a static mockup of a different screen as After. His words: unrelated photos are being reported as before and after.
Causes known so far: (2) the card requires each picture file to be unique, so the coordinator filed a copy of the same Before under each option; (3) was the coordinator's filing mistake, and nothing checks a pair; (1) is not reproduced: one guess is that the viewer drops a click silently after the question file is re-read.

## Touches
- Reproduce 1 with a rendered test: open a picture, switch option, switch back, with the question file touched in between; fix the cause; a dropped click must never be silent
- A proposal can name one shared Before per change, used by every option; the viewer and card open each option on its After and show the shared Before once
- Before and After become named fields in a design proposal rather than positions in a list; filing refuses a change with a Before and no After
- Guidance in the built-in skill text: both pictures of a pair come from the same fixture, state, width and capture path; a mockup option is labelled as a mockup
- A design pass for how a shared Before is shown on the card and in the viewer

## Leaves alone
- Approval meaning: a pick still approves exactly one proposal; existing recorded picks stay valid and readable
- Pull request Before/After tables and the paired viewer for pull requests
- The limit on pictures per question

## How to check
Rendered tests: switch options back and forth five times with a re-read in between and the picture changes every time; a proposal with a shared Before shows it once and each option opens on its After; filing a pair with only one named side is refused with a message that says how to fix it. Old proposals still open.

## Risk or cost
Changes the stored shape of a design proposal, which the skills launcher and the pull request check read (docket-gkh contract, docket-1cb): a coordinated change, old records must keep working.

## Visual change
Yes

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
