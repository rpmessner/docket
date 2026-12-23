---
id: docket-nwi.40
title: "Record the owner's decision to abandon a build before retirement, as a typed instruction a runner can trust"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged in #527: abandoning a build goes through an owner confirmation, recorded with the build's identity, that a runner can trust"
stage: "end"
---

## For you
When you tell an agent to abandon a build, that decision is recorded as yours before anything is retired, so an automated runner can act on it and nothing can retire a build by claiming you said so.

## Why now
Asked by the skills coordinator on 2026-12-21, from its runner work: the runner's rule for "the owner abandons a build" has no trusted fact to fire on. Docket's abandonment detection in `crates/docket-core/src/doc/loop_record.rs` recognises a receipt written after retirement, which cannot authorise the retirement. Dispatch gives you an exact phrase to resume a ticket and none to abandon one. Detail: skills repo, `builds/sk-xr6.59/report.md`, "Left for Docket".

## Touches
A typed abandonment instruction, written the way owner instructions already are (owner chat records it on the ticket; stop instructions are the nearest existing kind): a unique id, the ticket, the identity of the build it applies to (terminal and branch head, or whatever the loop record already uses to name a build), and your reason. The instruction reader exposes the kind and those fields in JSON, with its outcome state, so a runner can refuse one that is stale (the build identity no longer matches) or already handled.

## Leaves alone
What retirement does; the existing after-the-fact abandonment receipt; the runner and dispatch scripts, which live in the skills repo and adopt this afterwards. Nothing in the window.

## How to check
CLI tests: an abandonment instruction for a ticket with a live build is recorded with the build's identity and shows as pending with its kind; the same id cannot be recorded or handled twice; after the build is replaced by a new one, the old instruction reads as stale; an instruction naming a ticket with no build is refused with a message saying so. Only the owner role can write it.

## Risk or cost
Small. The identity must be something a later build cannot share, or a stale abandonment could retire new work.

## Visual change
No
