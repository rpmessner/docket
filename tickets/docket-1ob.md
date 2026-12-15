---
id: docket-1ob
title: "Pull request cards show the screenshots from the pull request"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-jei"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Resting pull request cards with images show View N screenshots (option A, owner pick docket-q-54eb0bb16417919b); one click opens the existing slideshow, Escape returns to the same place; nothing fetched before the click; Approve unchanged; rendered tests at both widths; gate exits 0."
---

## Why
Owner, 2026-12-14: "I know we have screenshots in our github PRs, but they arent making it back to our PR review cards in docket". He approved nine pull requests from the Pull requests tab without seeing their captures, and a colour change he did not want went through.

## What
The pull request card and reader in the window show the images embedded in the pull request body (before and after tables included), inline, at a readable size, with a click to enlarge. Today the body is rendered as text and images are dropped or shown as links.

## To decide in the design pass (present to the owner before building)
- Inline in the card, or a strip of thumbnails that opens a viewer
- How before/after pairs are laid out at the narrow width
- What is shown when an image cannot be fetched (private repo, offline): never a silent gap

## Acceptance
- [ ] A pull request whose body has a before/after table shows both images on its card without leaving docket
- [ ] Fetch failures say so; nothing is fetched from hosts other than the pull request's own repo
- [ ] Approve is still the same record and the same two clicks

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Correction, owner 2026-12-14: "I see, the pr display does show screenshots, but maybe there should be some way to click into the slideshow from the question card itself while its not in the focused state". The body above was wrong: images and a slideshow already exist in the opened pull request. Scope is now: an entry point on the resting card that opens the existing slideshow, chosen by the owner from a design pass.
