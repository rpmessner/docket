---
id: docket-dnc.30
title: "Keep the coordinator fed: go marks, wake-ups and a pull request view"
type: epic
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "All nine tickets closed: go marks, Pull requests screen with assent and a description card, wake-ups, build limit, desktop notifications, platform seam. Used end to end on 2026-12-13 (approve in the window, coordinator merges, wake-up arrives). README updated for readers: screens, approval queue, config."
---

## Why
Ryan, 2026-12-13: "what determines what you're working on moment-to-moment? I'd like to make sure docket can keep you fed with new work when you're idle" and "we should probably also have some kind of PR tab that lets you at least assent to PR merges or have a similar alert ... we don't have to be the source of truth on these, GitHub is much better for that, but we should have some kind of way to let me know what's holding things up".

Today the coordinator works only when Ryan types, a build reports, or an answer notice arrives. Nothing wakes it when work becomes available, 'ready' does not mean 'permitted', and Ryan has no one place that shows what is waiting on him.

## Done when
Ryan can mark tickets as go and see them get built without prompting; he can see and assent to waiting pull requests from the window; the coordinator is woken by the queue and by merges, within a limit he sets.
