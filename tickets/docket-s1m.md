---
id: docket-s1m
title: "A hold that waits on the owner adds a second, cryptic action when the real ask already exists"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-fow"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "An owner hold is refused when the ticket already has an open question or step, and when its reason reads as a note; a hold can point at an existing question or step, adds no action, shows the ask text and ends with the ask; hold --list marks old duplicates; gate exits 0. Open: existing duplicate holds are released by coordinators after install."
---

## What happens
Owner, 2026-12-14, relayed by the skills coordinator: "what does this waits on the owner's answer action I need to take mean? ... posting actions that are cryptic". Since docket-fow, every `docket hold <id> --waits-on owner` shows as a step on Your steps with the hold reason as its instruction. Coordinators write hold reasons as notes to themselves ("waits on the owner's answer to ..."). When the real ask already exists as a question or a step, the owner gets a second action, worded as a coordinator note, that he cannot act on.

An open question or step on a ticket already makes it `waiting_on_you`; the extra hold adds nothing but the duplicate.

## What to build
- `docket hold <id> --waits-on owner` is refused when the ticket already has an open question or owner step, with a message naming it and saying the ticket is already accounted. 
- A hold may point at an existing ask: `--waits-on <question id|step id>`. It records why the ticket waits, shows no extra step, and ends when that ask is answered.
- A plain owner hold (no existing ask) keeps creating the step, and its help text says the reason is shown to the owner as an instruction: what to do and what to expect. Consider an optional `--copy` like `step create`, or say in help that a command to copy needs a real step instead.
- Existing duplicate hold steps: list them in the report so coordinators can withdraw them; no automatic migration.

## Acceptance
- [ ] Refusal tested with an open question and with an open step
- [ ] Hold on a question id and on a step id: no extra step, pickup waiting_on_you with the ask's text, released on answer
- [ ] Help and spec updated; the JSON for a hold that points at an ask documented for the skills repo

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
