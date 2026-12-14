---
id: docket-dnc.37.18
title: "A step shows what it refers to and takes a result"
type: feature
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Steps carry evidence links and open tickets and documents in the document view; Done takes an optional result that is stored, shown and sent; rendered tests and gate pass."
---

Owner, 2026-12-13, on the first real step ('Run the first backup yourself: follow backup/README.md, then tell the coordinator the summary line', dot-ttt.32): 'I am not sure how I am supposed to act on something like this, there is no way to view the actual document.' Two gaps: the row names a file and a ticket but opens neither, and it asks for a result with nowhere to give one.

## Acceptance
- [ ] A step can carry evidence like a question does: `docket step create ... --evidence <path or ticket id>` (repeatable). Each shows on the row as a link that opens the document or ticket in the Split desk's existing document view. Reuse the question card's evidence component; do not build a second one.
- [ ] The ticket id on a row opens that ticket the same way.
- [ ] A repo-relative path to an existing file written in the instruction text is offered as a link too (same rule as wherever docket already links paths; if none exists, only explicit evidence links, and say so).
- [ ] Steps made from old owner holds (no evidence field): the held ticket is the link, and its body is one click away.
- [ ] Done takes an optional result: one line or a short paste (a field opened by Done when the step was created with --wants-result, or always available behind a small 'add a note' affordance: pick with ux-critique and say why). The result is stored on the step, shown in the done list, and included in the notice to the coordinator.
- [ ] Long instructions wrap without pushing the ticket id around; check 658 and 1198.
- [ ] step show --json includes evidence and result. Rendered tests with real clicks: open evidence, open ticket, Done with a result, Done without.
- [ ] Spec and README; the tickets skill wording is the skills coordinator's (report it, do not edit).
