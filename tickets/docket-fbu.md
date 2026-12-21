---
id: docket-fbu
title: "Words-only structure question on a design ticket -> docket question new refuses it without a capture per option"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["lesson"]
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 483."
stage: "end"
---

## For you
When an agent asks you to choose how a screen is structured, the question arrives with a rough picture of each option, so you never have to imagine a layout from a sentence.

## How to check
Lesson, 2026-12-20. What happened: docket-chat asked which navigation structure to build as a words-only choice, twice: docket-q-87b607c851f2ba9b (docket-d9w, which turned a two-tab merge into one tab for everything, rejected after it shipped as pull request 451) and docket-q-dd356fea552f1000 (docket-1ph.8). The owner wanted a picture per option. It looked right because design-pack step 4 says to settle information architecture before the mockups, and the existing mockup rule was read as covering the look only, not the structure.

Repeat: yes. Prose already existed (design rounds need owner mockups, 2026-12-14) and did not stop it, so this is a check, not more prose.

check: docket question new refusal, crates/docket-cli/src/question.rs
blocks: docket question new --ticket docket-1ph.8 --kind choice --title "Decision tabs: which structure to draw" --option "One bar: ..." --option "Two bars: ..." (ticket carries the design label, the question has options and no image evidence)
passes: docket question new --ticket sk-dlo --kind choice --title "Build space naming pattern" ... (ticket has no design label); and a --kind design question with one capture per option on a design ticket

The refusal names the next step: ask with --kind design and a capture for each option; a rough mockup is enough for a structure question. Size: only choice and multi questions on tickets with the design label. Build state: filed, not built.

Rewrite, do not append: design-pack step 4 in the skills repo ("ask the user to run /information-architecture before the mockups") changes to say each structure option put to the owner comes with a rough mockup. That edit belongs to the skills coordinator.

## Visual change
No
