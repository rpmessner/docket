---
id: docket-dnc.6
title: "Questions on the command line"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.3","docket-dnc.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #17: question commands and lifecycle; round trip and refusals verified in a scratch repo; gate passes"
---

## What to build
Question records in `questions/` of the main checkout (decisions 16 to 19): the file shape, ids with the repo prefix and a q marker, and `docket question new|ls|show|answer|withdraw|evidence|reopen|wait`. Question status is a transition table with a pure step function, exactly the state table and six rules in the spec. `wait` watches the file, returns on answered, needs evidence or withdrawn, and keeps waiting through open and set aside. How a run by Ryan is told apart from a run by an agent for `answer` is the builder's choice.

## Interfaces
Produces: the question model and the answer operation (write the file, then return what to send) used by the window.

## Acceptance
- [ ] Every rule under the question state table has a test, including: an agent-invoked `answer` is refused without Ryan's explicit flag; a withdrawn question refuses an answer; history keeps every answer and reopening
- [ ] `question new` then `question wait` in one process, answered from another: `wait` prints the answer and exits 0
- [ ] `wait --timeout` exits distinctly on timeout
- [ ] Commands run from a build worktree write to the main checkout
- [ ] Missing evidence or recommendation on `new` warns

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

## Notes
- 2026-12-13 user: 2026-12-12 Ryan: the question lifecycle is declared with docket-fsm. State machines use the in-house docket-fsm crate (spec decision 5a; research: notes/2026-12-12-research-rust-state-machine-library.md).
