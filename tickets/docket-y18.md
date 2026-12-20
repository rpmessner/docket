---
id: docket-y18
title: "Refuse an exact repeat of an answered question; standing answers"
type: feature
status: closed
priority: 3
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 458."
stage: "end"
---

## For you
When an agent files a question you've already answered, word for word, docket refuses it and prints your earlier answer instead, so you stop being asked twice. On a question you can also pick "Always", which stores the answer as a standing answer that is shown to any agent filing the same question.

## Why now
Owner picked this from the foreman survey (sk-q-7e3bedf127a31a55, item 7). foreman had it (fm-cxv.5) after a retro of 498 questions found repeat asks after a no.

## Touches
docket question new (the repeat check and its message), the question record (a standing flag), and the answer form (an "Always" choice).

## Leaves alone
Questions that differ in wording or ticket; withdrawn questions.

## How to check
Answer a question, then file the same title and ask on the same ticket: the CLI refuses with the earlier answer and its ID, and nothing appears in the Inbox. Mark an answer Always, then file it on another ticket: refused with the standing answer. A CLI test covers both.

## Risk or cost
Small; the match must be exact, so near-repeats still get through.

## Visual change
Specified
> refuse an exact repeat of an answered question and show the earlier answer

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
