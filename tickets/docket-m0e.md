---
id: docket-m0e
title: "Long intro notes on step cards run off the card"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "A long intro note on a step card wraps inside the card; merged in #628"
stage: "end"
---

## For you
On a step card with numbered actions, a long intro note wraps inside the card, like the other lines do. Today it runs past the card's right edge and the rest can't be read.

## How to check
A window test draws an opened step card that has actions, one long intro note and no pictures, at narrow and wide widths. The whole note stays inside the card and takes more than one line. It fails before the fix. A short note still sits beside the action count.

## Visual change
Specified
> visual defect on some cards

## Details
Cause, read from the code at d02f13f6 (not yet reproduced in a test): `rich_content` in `crates/docket-window/src/steps/rich.rs:370` has its own branch for exactly one intro note and no pictures. It puts the note in the same row as the action count badge, as a plain `div()` with no width limit, so the text keeps its full one-line width and is cut off at the panel edge. Two or more notes go through `annotate` and wrap.

The fix keeps the current look: only the wrapping changes. Check the same card in every place that uses `rich_content`.

Seen on form-engine step fe-s-be8af3dcf8de089f, whose note is 192 characters.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
