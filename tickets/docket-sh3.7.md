---
id: docket-sh3.7
title: "Owner records leave .git/docket for an owner-only place"
type: task
status: closed
priority: 2
parent: docket-sh3
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "out of scope: owner parked signed far approval 2026-12-19 (via docket-chat): 'I don't think I really need to be able to actually say merge from them, I can always just go to the gh console and merge there from any machine, all I really need is a link to it.' Replaced by docket-ocg. Agent user and agent GitHub account kept."
---

## For you
Go marks, holds, questions, steps, build limit and approval records live in each repo's .git/docket. Agents must be able to write .git to commit, so under rule 1 an agent in the shared group could rename .git/docket and put its own in place, forging Go marks or a merge approval. These records move to an owner-only place outside the repo (for example under the owner's data directory, one folder per repo), so file ownership protects them. Found by docket-sh3.1's build. Spec: docs/specs/rule-1.md (decision 2: owner records stay owner-only).
## Why now
Agents can't move to the agent user (docket-sh3.2) until this is closed; otherwise the separation protects nothing that matters for merges.
## Touches
docket-core's store paths for git_common guard paths, a one-time migration that moves existing records (keeping a copy until checked), docket guard paths, the merge guard's reads, and readers that agents use (agents still read tickets, questions and holds, but through docket commands as the owner's records stay readable).
## Leaves alone
Tickets and documents in the checkout (tracked files).
## How to check
In a scratch repo: records written before the migration are read after it; .git/docket holds nothing owner-only afterwards; docket guard paths lists the new place; verify-merge passes; a write from another user to the new place is refused by permissions.
## Risk or cost
High: every reader of those records moves; must migrate without losing a Go mark or approval.
## Visual change
No

## Notes
- 2026-12-18 user: Do not install before dot-xpw and sk-em2 merge and the hooks are reinstalled (skills coordinator t2j7, 2026-12-18): the current hook rejects the new guard paths key set and its fallback refuses every docket command.
- 2026-12-19 user: 2026-12-19 coordinator: sk-em2 (skills PR 199) and dot-xpw have merged, so publish and install are unblocked. Before publishing: resume, merge the integration tip, and re-run the locked gate. If #382 (docket-a03) merges first, its owner-only work-branch file in the Git common dir must move with the other owner records (owner_record_names, migration, guard paths). Whichever of the two merges second reconciles.
- 2026-12-19 user: 2026-12-19 coordinator: closed unpublished. Branch feat/docket-sh3.7-owner-records (local, head a9ebb736, gate ok) and worktree docket-ownerrecords are kept, not deleted.
