---
id: docket-xg4.27
title: "Withdrawn questions move to Answered"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.23"]
related: []
supersedes: []
discovered_from: docket-xg4.19
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 448."
stage: "end"
---

## For you
Build the approved withdrawn questions spec (docs/specs/withdrawn-questions.md on spec/docket-xg4.19-withdrawn, approved in docket-q-30662d0608b87d6c): withdrawn questions leave Questions and appear in Answered with a muted Withdrawn pill, as compact cards that expand; a Withdrawn filter in Answered; Waiting for evidence stays in Questions; the Answered count is unchanged. Mockups first: the compact and expanded card come to the owner as pictures.

## Why now
Spec docket-xg4.19 approved.

## Touches
Questions list grouping, Answered list and filters, the withdrawn card.

## Leaves alone
Question states and storage; waiting and answered cards; Waiting for evidence.

## How to check
The spec's acceptance checks: open/answered/withdrawn fixture lands in the right places; collapsed card hides options, Recommended and evidence; Answered count unchanged.

## Risk or cost
Small; window only.

## Visual change
Yes
