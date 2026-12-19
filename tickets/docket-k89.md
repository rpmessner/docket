---
id: docket-k89
title: "Adopt the skills factory file (.factory/imports/house.yaml)"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 398."
stage: "end"
---

## For you
Skills PR 209 (sk-xr6.5) lets each repo carry .factory/imports/house.yaml with its own notes per build stage, and launch.py refuses to launch while the file is invalid. Adopt docket's version from the skills draft, corrected.
## How to check
python3 ~/dev/utils/skills/skills/dispatch/scripts/repo_factory.py --require passes in the main checkout and a build launches with the file in place.
## Visual change
No

## Notes
- 2026-12-19 coordinator: draft at ~/dev/utils/skills/builds/sk-xr6.5/evidence/docket-factory.yaml. Corrections before adopting:
  - The Mac review note is wrong. Docket never runs the hosted macos.yml; a Mac check is a per-step check at the exact head, asked of the work_mac docket session.
  - The integrate note should not say who merges into main by pronoun; say the owner.
  - The coordinator already launches through dispatch's launch.py, so no launcher move is needed; docs/coordinator.md may need updating to say so.
  - AGENTS.md's 'no stage key' is about ticket files. The factory's stage names label notes per launch stage, so the two don't clash; confirm the docket window doesn't need a ticket stage key.
- 2026-12-19 docket: Backlog: Created without an approved epic
