---
id: docket-7h9
title: "Render Mermaid diagrams in the document reader"
type: feature
status: closed
priority: 3
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-21
close_reason: "Merged as pull request 499: the document reader draws Mermaid diagrams natively with the source one click below, per the owner pick Code below diagram; gate exit 0 at d8b86b37."
stage: "end"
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
- 2026-12-20 user: 2026-12-20 coordinator: acceptance is native semantic parity with the Mermaid CLI (same nodes, labels, links and transitions; mirrored sequence actors per default), not identical layout. Follows the owner's written answer: native Rust in the window, the Mermaid CLI only for browser or other media. Layout differences go under 'Differs from the pictures' in the PR for the owner to see before approving.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: fix round queued (slot asked), findings from t4d6 review of report-r2 as the build recalled them: the source pane draws an extra blank row at the bottom (the fence trailing newline) in code-open and the syntax-error pane; check the open chevron is vertically centred. Then merge the tip, recapture cropped to the reader, gate.
