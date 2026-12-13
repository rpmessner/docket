---
id: docket-dnc.26
title: "Window: open evidence that is not Markdown (HTML in the browser, images in a viewer)"
type: task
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
close_reason: "merged in PR #45; Ryan confirmed the image viewer in his own window; HTML-in-browser untried by him"
---

## What to build
Ryan, 2026-12-13, on the question asking him to choose between three UI mock-ups: "there's really no good way for me to view them in the interface as it exists, can we at least allow us to open them up in a browser if they're html mockups or some other method; if they're images we should get a nice modal image viewer going anyway (or just tie into omarchy image viewing capabilities)".

Evidence items and links in rendered documents that point at local files other than Markdown must be openable from the window.

## Acceptance
- [ ] An HTML evidence file opens in the default browser from the question card and from the drawer
- [ ] An image evidence file opens in an in-window viewer: fit to window, zoom, next/previous among that question's or document's images, Esc closes, and a control to open it in the desktop's image viewer
- [ ] Any other local file type opens with the desktop default
- [ ] Only files inside the repo and http(s) links are opened; a missing or outside path says so on the card
- [ ] Ryan opens the triage mock-ups from the triage question without leaving the window to hunt for the path
