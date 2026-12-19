---
id: docket-7h9
title: "Render Mermaid diagrams in the document reader"
type: feature
status: open
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: null
close_reason: null
---

## For you
Mermaid blocks in documents (design packs, specs, notes) show as diagrams in docket's reader instead of code, with the code one click away.

## Why now
Owner picked this from the foreman survey (sk-q-7e3bedf127a31a55, item 10). Design packs are mostly Mermaid, and the reader shows them as code today.

## Touches
The document reader's Markdown rendering.

## Leaves alone
The Markdown files themselves; other code blocks.

## How to check
Open a design pack: each Mermaid block draws as a diagram, matching the Mermaid CLI's output. A very large block draws within a size limit, off the UI thread, and never freezes the window (foreman's fm-ys4 lesson). A block that fails to parse shows its code and the error.

## Risk or cost
Medium: a renderer dependency, and layout cost on large diagrams.

## Visual change
Yes

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
