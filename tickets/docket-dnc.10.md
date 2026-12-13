---
id: docket-dnc.10
title: "Window: Questions screen and answering"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.6","docket-dnc.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #37; Ryan answered a question in the window on 2026-12-13"
---

## What to build
The Questions screen (decisions 18, 20): cards for confirm, choice, multi and text, each also allowing a written answer, ask for more evidence, and not now; evidence entries open in the drawer; answered questions kept below. Answering writes the file first, then sends to the asker's terminal through Herdr; a failed send leaves the answer recorded and says so. A graph node with an open question carries a badge. This is the only write the window makes.

## Acceptance
- [ ] States and copy: none waiting; answered and sent; answered, send failed
- [ ] Round trip with Ryan in Herdr: an agent runs `question new` then `question wait`; Ryan answers on the card; `wait` prints the answer and exits 0; the file shows the answer and history; the asker's terminal received the message
- [ ] Repeated with the asker's terminal gone: answer recorded, card says not delivered, `wait` run again returns the answer
- [ ] Changing an answer reopens the question and tells the asker

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.
