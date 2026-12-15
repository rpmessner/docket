---
id: docket-n19
title: "The merge approval comparison reports every case as a discrepancy: the harness has drifted from the hooks"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-4bo.14
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "The comparison harness calls the approval library directly and runs the wrapper and pi guard in a temporary home with the parser and a configured checkout: 0 discrepancies against hooks 6288f30 and pi guard 88af1fb (re-run by the coordinator); a side that answers the same for every case is reported as a harness fault; gate exits 0."
---

## What happens
The verify-merge comparison (.agents/skills/verify-merge/verify-merge.py) reports 573 discrepancies on the integration branch as well as on a build branch: for every fixture and command the direct Python policy answers allow, and the shell wrapper and the pi guard answer deny. Found by the docket-4bo.14 build on 2026-12-14; reproduced by the coordinator on the integration branch, so it predates that build.

The installed hook itself does enforce: fed as data only, it refused merge commands for two pull requests with no approval on record ("No approval on record for ...") and allowed two with an owner approval. So this is the comparison harness drifting from the hooks, not the guard failing open. The skill pins hooks at c9c6b1d and the guard at 4d1c898; the dotfiles hooks have since moved the merge check behind a shared parser in the wrapper (dot-ufr, dot-ieu), read through file descriptor 3, and gated on a switch file under the config folder.

Until it is repaired, a change to question transitions, approval records or merge command policy cannot be checked against the two guards, which is the check the skill exists for.

## What to build
- Bring the harness up to the current hooks and guard: how each policy is invoked, the switch file in its temporary home, the checkout config the wrapper now reads. Update the pinned commits.
- A discrepancy count of every case is a harness fault, not 573 findings: make the harness detect "one side answers the same for everything" and say so.
- Run it in the gate if it can run without the other two repos present; otherwise document who runs it and when.

## Acceptance
- [ ] Zero discrepancies on the integration branch against the current dotfiles hooks and pi guard, or each remaining one explained as a real finding
- [ ] The all-same-answer case is reported as a harness fault
- [ ] Skill text updated with the new pins and invocation

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
