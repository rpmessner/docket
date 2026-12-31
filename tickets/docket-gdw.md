---
id: docket-gdw
title: "Eight tests about telling a terminal its answer fail on main"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: 2026-12-31
close_reason: "No change or PR needed. Existing fix a6787da69 on origin/main reads Foreman Records asks rather than failing the notice ledger read. Reproduced the old failure on d32a6554d with a synthetic Records ask; all eight targeted tests passed with the same fixture at clean assigned HEAD 397034e95f01222148949417911c459586e0b892, and the full gate passed at that HEAD."
---

## For you
docket's own checks pass again, so a real failure is not hidden among eight old ones.

## Why now
Eight tests fail on main. They failed the same way before the header change merged on 2026-12-30, and again on 2026-12-31. Each build has to work out that they are not its fault.

## Touches
Tests about sending an answer to a waiting terminal, in the core, the command and the window. Fix the behaviour instead if the tests are right.

## Leaves alone
What the owner sees when answering a question, unless the tests have found a real fault.

## How to check
The full checks pass on main with no tests skipped or removed.

## Risk or cost
Small.

## Visual change
No

## Details
Seen on commit d32a6554d, all to do with a terminal that should be told about an answer:
- a_stale_question_response_does_not_replace_the_saved_answer
- evidence_request_stays_pending_until_valid_evidence_arrives
- an_undelivered_notice_still_saves_exactly_one_record
- answers_are_published_before_delivery_and_never_logged
- delivered_answer_is_journaled_without_its_text
- resent_answer_is_journaled_once_when_it_is_delivered
- failed_answer_warns_only_on_its_checkout_after_switching_mid_delivery
- failed_answer_is_a_priority_decision

The cause is not known. They may depend on something about this computer.
