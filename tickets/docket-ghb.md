---
id: docket-ghb
title: "A place for things that need the owner but are not decisions: steps, with Done"
type: feature
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Owner steps: record, commands and the Your steps tab the owner picked (docket-q-351032bf3c85f255); Done and Cannot do notify once; existing owner holds appear as steps; rendered tests and gate pass."
---

Owner, 2026-12-13, to the skills coordinator: does docket need a surface for things that need his input but are not decisions? Coordinators keep such asks in chat because docket has nowhere for them: 'docket hold --waits-on owner' is refused unless the ticket is approved and ready, and a confirm question reads as a decision with accept and decline. Same day he found the Go badge counting such steps with nothing to mark; they now sit uncounted under a heading in the Go tab.

## Acceptance
- [ ] A coordinator can record an owner step on any open ticket (ready, in progress or blocked) or on no ticket: the instruction in plain words, what the coordinator will do when it is done, optional command or path to copy.
- [ ] The owner sees all his steps for a repo in one list with its own count, separate from Go (which counts only tickets he can mark) and from Questions (decisions). Where it lives (its own Decisions tab, or a section) is a design choice put to the owner with rendered variants before building.
- [ ] Each step has Done (and Cannot do, with a line of why). Done notifies the repo's coordinator once, like an answer; the step leaves the list and stays in history.
- [ ] Existing owner holds on approved tickets appear in the same list; one concept, not two.
- [ ] Steps are record or live steering per the three-kinds rule: decide and state it in the spec.
- [ ] Command line: create, list --json, done; the owner flag only on done.
- [ ] Skills side (separate ticket there): coordinators file a step instead of asking in chat.
