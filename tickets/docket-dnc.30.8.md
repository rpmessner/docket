---
id: docket-dnc.30.8
title: "Pull request card: description and screenshots rendered in the window"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: ["docket-dnc.30.5"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 55, approved from the window."
---

## What to build
Ryan, 2026-12-13: "we should also be able to display the PR description markdown in a merge card along with the screenshots". Opening a row on the Pull requests screen shows a card with the pull request's description rendered as Markdown, its embedded images shown inline, and Approve on the card, so he can decide without leaving docket. GitHub stays the source of truth (decision 22c): nothing is stored beyond a cache.

## Acceptance
- [ ] Clicking a row (not its Approve button) opens a card: title, status, branch, age, the body rendered with the window's existing Markdown rendering (headings, lists, tables, code and diff blocks), and a link out to GitHub
- [ ] Images embedded in the body render inline, including from private repos (fetched through gh's authentication, off the UI thread, cached); clicking one opens the existing image viewer
- [ ] Before/after tables of images lay out side by side when the card is wide enough
- [ ] Loading, failed-image and empty-description states are designed and shown; a failed image shows its link
- [ ] Approve on the card behaves exactly as on the row, including the epic prompt
- [ ] Mermaid blocks show as code (stated limit)
- [ ] Ryan reads a real pull request with screenshots in the card and approves from it
