---
id: docket-wzf
title: "Work approvals: agents must give a ticket enough substance before it asks for your approval"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Spec and design pass done: docs/specs/work-approval.md with the seven owner decisions, exact refusal text, layout B and three build slices (filed separately). Nothing enforced yet."
---

## Why
Owner, 2026-12-14: "I'd also like to force agents to flesh out approvals a bit for work tickets". Today a ticket can land on the Work approvals tab with a title and a thin body, and he approves on the title. That is how a colour sweep got approved under a badge title.

## What (to settle in tight-spec with the owner, then build)
A ticket presented for approval must say, in plain words and in a fixed order the card can show: what changes for him (what he will see or be able to do), why now, what it touches and what it deliberately leaves alone, how he will know it worked, the risk or cost, and whether it changes how anything looks (which routes it to design approval, docs/specs/design-approval.md).
- Enforcement, not advice: docket refuses to present (or flags as "not ready for approval") a ticket missing those parts, the way a design pull request without captures is refused. Decide where: `docket new`, `docket check`, the Work approvals card, or all three.
- The card shows those parts, not a wall of ticket body.
- Existing tickets: say what happens to the ones already waiting.

## Open decisions for the owner
- Which parts are required, and whether small chores get a shorter form
- Refuse or flag
- Whether agents may file at all without them, or only cannot ask for approval

## Acceptance
- [ ] A ticket without the required parts cannot be approved from the card, and the card says what is missing
- [ ] The parts render on the card at both widths (design pass first: this changes the Work approvals card)

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
