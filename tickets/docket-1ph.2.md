---
id: docket-1ph.2
title: "Phone inbox: prove the owner-only write setup"
type: task
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 472."
stage: "end"
---

## For you
Before the phone can write anything, a tested setup in which only your account can type into the inbox terminal or run its owner actions, and a check docket runs before any phone write.

## Why now
Phone inbox spec (docs/specs/phone-inbox.md, decision 2), approved in docket-q-beffca1167adef2d; breakdown approved in docket-q-f2b7ffa84ef5548f.

## Touches
A written proposal for the owner account and Herdr core separation; a scratch proof with test accounts; docket's owner-boundary check.

## Leaves alone
Your real accounts, keys, Herdr config and agent access: the proposal is a step for you, and nothing on your machine changes until you agree (spec Ask-first boundaries).

## How to check
In scratch, with real distinct access contexts and no production records: a non-owner terminal can't reach the owner terminal's input or operation; an unproved session fails closed even with read access; a same-UID unrestricted agent session doesn't count as a passing negative test. The boundary check reports proved or not proved from operating-system and Herdr access controls, never from a label, process name, SSH environment or --owner.

## Risk or cost
High: this is the security boundary for every phone write.

## Visual change
No

## Details
Interfaces: produces the owner-boundary check (proved or not proved, with a reason) that tickets 4 and 5 call before showing a write and again before saving.
