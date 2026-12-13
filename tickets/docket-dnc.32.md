---
id: docket-dnc.32
title: "Docket names a role, not a person: remove the owner's first name from flags, formats, help and docs"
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
close_reason: "Merged in pull request 57, approved from the window. Old flag kept as a hidden alias."
---

## What happened
Ryan, 2026-12-13: "we seem to be overfitting on my personal name a lot in the docs, and it's even leaked into command line options for docket". The public repo has the flag --ryan (question answer, go, build-limit), the stored form go: {"by":"ryan"}, the error type RyanOnly, help and skill text ("Only Ryan may answer"), and the spec and design documents written around one person. Counts at filing: 114 lines in crates, 42 in docs, 1 in AGENTS.md.

## Acceptance
- [ ] One role term (decided by the question on this ticket) replaces the name in flags, stored formats, type names, help, skill text, window copy, spec, design and AGENTS.md
- [ ] Old spellings keep working where a file or a habit depends on them: the old flag is accepted as a hidden alias with a deprecation line; a stored by value of the old name still parses and is rewritten to the new form on the next write; check stays valid on today's repos (docket, skills, dotfiles, form-engine)
- [ ] The role's display name is optional config (default: the role term), used only in window copy
- [ ] History is not rewritten: existing tickets, questions and build records keep their words
- [ ] A text guard or test fails the gate if the name reappears in crates or docs (the guard itself is protected: propose, do not edit)
- [ ] The house skills and hooks that call the old flag are listed for the coordinator to update

## Notes
- 2026-12-13 user: Decision (question docket-q-933f289756e42b40, 2026-12-13): the term is owner. "owner is good; later if we make this something for collaborators we can distinguish different roles, but that's a good start". So: one role now, named so that more roles can be added later without another rename.
