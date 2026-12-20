---
id: docket-xg4.24
title: "One status vocabulary across ticket views"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.23"]
related: []
supersedes: []
discovered_from: docket-xg4.16
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 440."
stage: "end"
---

## For you
Build the approved status vocabulary spec (docs/specs/status-vocabulary.md on spec/docket-xg4.16-status-vocabulary, approved in docket-q-3cb441711d328ca1): five ticket states (Blocked, Ready, Building, Stalled, Done) from one derivation, in one order, on List, Board, Graph, Timeline and the reader; no raw file status or 'claimed, nothing running' in views; pull request cards say Mergeable, not Ready; epics show a progress count. Mockups first: the Stalled mark and the reader's Children list come to the owner as pictures.

## Why now
Spec docket-xg4.16 approved. Builds on the shared styles from docket-xg4.23.

## Touches
Ticket state derivation in the window and every ticket view that shows a state; the footer stalled count; the All projects pull request bar word.

## Leaves alone
Ticket files and CLI wording; pull request words other than Ready to Mergeable.

## How to check
The spec's acceptance checks: one ticket per state reads the same on every view; no raw status or 'claimed, nothing running' in view code; decision 4's order everywhere; footer count matches.

## Risk or cost
Touches every ticket view; one change with before and after pictures.

## Visual change
Yes
