---
id: docket-jei
title: "Bring the colours back: status, warning and approval colours removed by av0 and 2cn"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-av0"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Herdr look: shared tabs, pills, buttons and card frame from own widgets, bundled Lucide icons and Geist, all colours from the Omarchy theme; state, attention and outcome colours restored on every screen including the design question card. Owner pick recorded on the design card. Gate 0 on 8dc1f5a."
---

## Why
Owner, 2026-12-14, after the build with pull requests 158 (docket-av0) and 154 (docket-2cn) was installed: "I dont' like losing all our colors in the latest round of revisions" and "I dont' ever remember reviewing any mockups for these changes".

What happened: docket-av0 was titled as one needs-you number per project, but its commit da5cd01 also removed colour from 28 files (warnings, errors, pull request states, the green Approved and Recommendation lines, timeline legend, diff lines) under a rule that each colour means one thing. docket-2cn made secondary text greyer and titles no longer blue. Both came from an agent-written design critique. Neither was shown to the owner as a mockup before building; the colour sweep was one line under Not verified in pull request 158.

## What
Restore every colour use to what it was at ea9ef12 (the build before these two), keeping the parts that are not about colour: one needs-you number per project with the breakdown inside, all four Decisions tabs fitting, titles opening tickets. Remove the colour table from the spec or rewrite it to describe what is restored.

Whether any of the quieter-text change (docket-2cn) stays is the owner's choice from side-by-side captures, not the build's.

## Acceptance
- [ ] Side-by-side captures (ea9ef12, now, restored) of Board, Go, Pull requests, Timeline, a question card and a diff, at both widths, shown to the owner BEFORE the pull request
- [ ] Every colour use changed by da5cd01 is back, listed in the report
- [ ] The one-number badge and tab layout still pass their tests

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Owner, 2026-12-14: "making one color do one thing doesnt mean getting rid of all the colors; now its monochromatic and boring and I get less information". So the target is not a plain revert: keep a colour table where each colour has one meaning, and give colour back to everything that carried information (warnings, errors, failing/conflicts/sent back, approved, recommendation, timeline legend, diff lines, badges if he picks them). First deliverable is a design pass: two or three options as side-by-side captures against the build before av0 (ea9ef12), presented to him as a question; build only what he picks.
- 2026-12-14 user: Owner, 2026-12-14: wants a competing "make it pretty" design influence instead of the minimalist one, in the spirit of the Omarchy desktop, and "we should also take good design influence from herdr itself". A second reviewer writes builds/docket-jei/pretty-direction.md; the design pass renders it as option C beside the exact restore.
- 2026-12-14 user: Owner 2026-12-14: 'like herdr' = in the abstract and at the code level, not Herdr as installed; all colours come from Omarchy. Option C: Herdr's shapes, anatomy and icons with Omarchy colours, sizes at Herdr zoom 1.
- 2026-12-14 user: Owner picked C: Herdr look (docket-q-0b673a42ee5435e1). Phase 2 building: own widgets composed like Herdr, Omarchy colours, no new dependency; tracked assets (icons, Geist) need his say first.
