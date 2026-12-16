---
id: docket-hp7.2
title: "Docket verifies a design line and a pull request body itself"
type: feature
status: closed
priority: 2
parent: docket-hp7
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 223 merged; verify-design and check-body both return complete for the real docket-4kb.8 line and body after install."
---

## For you

Publishing a design pull request cannot be blocked or passed by a Python parser that reads the body differently from docket.

## Why now

On 2026-12-15 you asked: "let's critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster". A read-only review measured the scripts and found record logic copied out of docket into Python, some of it already disagreeing with docket. launch.py checks the four-part Design line by hand (three times per publish) and closeout.py has 110 lines of regular expressions parsing the pull request body's Design, Visual change, Captured and table rows.

## Touches

Two read-only verbs in docket-core beside the existing design review code: verify a Design line against the answered question; check a body file against the picked option's changes for a base and head.

## Leaves alone

What the rules are. The scripts' git and GitHub steps.

## How to check

The seven design pull request bodies published on 2026-12-15 pass; each rule has a failing example; the scripts' own tests can be pointed at the new verbs.

## Risk or cost

Rules must match the window's checklist exactly: use the same functions.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
