---
id: docket-p9m.19.11
title: "Collisions: a late launch-failed after edits cannot free the file"
type: bug
status: closed
priority: 1
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged as pull request 510: launch-failed refuses after the build has edited its worktree and keeps the file claim; the formal check now requires it, and gap 2 left the known gaps."
stage: "end"
---

## For you
A launcher that reports a launch failed after its build actually ran and edited files can no longer let another ticket be granted the same file.

## Why now
The formal check in pull request 505 (docket-p9m.19.3) found and pinned this gap. It is an overlap, the thing collision rules exist to prevent. The owner chose to file both gaps under the collisions epic (docket-q-bba744988f7e7f6d, 2026-12-21).

## Touches
Paths: crates/docket-core/src/slots/, crates/docket-cli/src/slots.rs, crates/docket-core/src/slots/reading/collision_model.rs, .agents/skills/verify-collisions/SKILL.md

The shortest trace is in the skill's known gaps, item 2, from `a_late_launch_failure_needs_fresh_evidence`:
1. A slow capacity reader reads Git before the lock.
2. docket-2 is granted, and its build edits `shared.rs` and closes without a `started` line.
3. Its launcher runs `launch-failed`. `verify_failed_launch` accepts because no terminal is live.
4. The stale reader then grants docket-1 the same file while docket-2's worktree is dirty.

`verify_failed_launch` refuses only on Herdr evidence, not on a worktree with edits. Close the gap by refusing a late launch-failed when the ticket's worktree has edits or commits past its base, or by making a grant revalidate Git evidence taken under the lock. Pick whichever keeps the lock short.

## Leaves alone
Launch failures with no edits, which still return the ticket to Waiting; the grant line order; record-only mode.

## How to check
- The two-reader trace no longer reaches an overlap. In the formal check, `a_late_launch_failure_needs_fresh_evidence` now requires exclusion, and gap 2 leaves the skill's known gaps list (`verify-collisions.sh` passes).
- A launch-failed with an untouched worktree still frees the slot.
- A launch-failed after edits is refused with a message naming the edited worktree.

## Risk or cost
Medium: grant revalidation and the launch-failed path for every project.

## Visual change
No
