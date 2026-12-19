---
id: docket-nwi.20
title: "Jev scores at Go for opted-in projects"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.9"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 402."
stage: "end"
---

## For you
At Go, and again if the body changes before start, an opted-in project's ticket is scored once by Jev (two Choices: model needed, size bucket), behind one scorer interface with a fake for tests.
## Why now
Part of the approved build-slot spec (docs/specs/build-slots.md, owner approval docket-q-ed41066d8bd1d891); breakdown approved in docket-q-d61778452a6aff67.
## Touches
See Details.
## Leaves alone
Anything outside this ticket's Details; other slices of docket-nwi.
## How to check
The Acceptance checks under Details.
## Risk or cost
Part of slot allocation for every project on this machine; see the spec's Merge-risk notes.
## Visual change
No
## Details
Draft ID D12. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D1
- Visible: no
- Owner step on this ticket: set the TypeSafe key on this machine.

**What to build.** At Go, and again if the body changes before start, an opted-in project's ticket is scored once by Jev (two Choices: model needed, size bucket), behind one scorer interface with a fake for tests. The score record lives beside the Go mark with confidence, time, body hash and the pinned Jev model ID, and is kept after close. A coordinator override with a reason wins. Below 0.55 or missing means medium on the default builder. The opt-in and the key live only in machine settings; a machine without them sends nothing. Ranking reads only stored scores; nothing is scored at slot time.

**Interfaces.** Produces `JevScore { at, jev_model, body_hash, model_pick, model_confidence, size_pick, size_confidence, override }`; consumed by D1's size tier and exposed in capacity JSON for the launcher.

**Acceptance.**
- [ ] No key, or project not opted in: no request is made; the ticket ranks as medium.
- [ ] Opted in with the fake: one request at Go; none at slot time; a body edit before start rescores once; after start, none.
- [ ] Each record names the pinned model ID; an override with a reason wins and is kept beside the score.
- [ ] Jev down or slow (past a 5 s deadline): Go still succeeds, ticket ranks as medium.

**Pack slice.**

```mermaid
erDiagram
  TICKET ||--o| JEV_SCORE : "+ at Go"
  JEV_SCORE {
    string jev_model "+ pinned ID"
    string body_hash "+"
    string model_pick "+"
    string size_pick "+"
    string override "+ value, reason, by, at"
  }
```

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
