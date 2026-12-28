---
id: docket-n0r.18
title: "Approve counts on planning pull requests with no build log"
type: bug
status: closed
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #653: records PRs count the owner's Approve without a loop record"
stage: "end"
---

## For you
A planning pull request with no build behind it (like #643, the controls docs) can't merge even after you approve it. docket wrongly says its review was skipped. After this fix, your Approve counts.

## Why now
You approved #643 on 2026-12-27 and docket refused it with `review_skipped`. Every docs pull request from owner-chat planning (Triage, controls, and the next ones) hits the same refusal.

## Touches
- How docket reads a ticket's stage log from its cached records branch when deciding whether review was skipped (`crates/docket-core/src/pull/merge_types.rs`, `records_copy` and `blob`; `pull/review_skip.rs`).

## Leaves alone
- The review-skip rule itself (docket-n0r.14): a build whose log says review was skipped as risky still can't merge.
- A stage log that exists but can't be read still refuses.

## How to check
- A records branch with no `builds/<id>/loop.md` and no local loop reads as "no skip on record", and the Approve counts.
- A records branch whose `loop.md` is a symlink or unreadable still refuses.
- `docket pull show https://github.com/rpmessner/docket/pull/643 --json` returns `owner_approved` after the owner's Approve.

## Risk or cost
Low. It narrows one refusal to the case it was meant for, in a merge guard, so the verify-merge checks run.

## Visual change
No

## Details
Cause: `review_skip::read` finds no local `builds/docket-1d6/loop.md`, so it reads the cached `origin/chore/docket-1d6-records` ref. That branch has no `loop.md`, because docket-1d6 was planned in chat and never built. `blob()` returns `None` both for a missing path and for a malformed entry, `records_copy` turns that into an error, and `read` returns `Skip::Unreadable`, which `review_skipped` treats as a refusal. A missing path should be `Ok(None)`, which gives `Skip::Settled`.

Seen at head ca751ec1 of #643: `{"approved": false, "reason": "review_skipped"}`.
