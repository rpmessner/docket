---
id: docket-p9m.16
title: "Merge verdict by type reads head-bound check entries"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-bzn","sk-zss.3"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 460."
stage: "end"
---

## For you
A personal or prototyping pull request still merges without your Approve after a gate rerun, a fix round or a skipped review, because docket can read the check recorded at the new head.

## Why now
docket-bzn reads the stage log's build→review and review→publish heads only. Those cases have no head-bound evidence, so they read not approved (safe, but the type rules don't apply). Skills sk-zss.3 adds a check entry recorded at each head.

## Touches
docket's merge verdict by type: read stage-log check entries ({at, kind: check, check: gate|review, head, result, stage, foreman, evidence}) alongside the existing moves; for a given head the latest entry wins; gate result pass|fail, review pass|findings|sent-back.

## Leaves alone
Writing the entries (skills); production answers; guards.

## How to check
Verdict tests: a rerun gate entry at the new head plus review pass answers type_personal; a later fail at the same head answers not approved; a review findings entry answers not approved; a prototyping project with a gate entry and no review answers type_prototyping where the table allows it; an entry for another head is ignored.

## Risk or cost
The merge verdict; production must not change.

## Visual change
No

## Notes
- 2026-12-19 user: Coordinator, 2026-12-19, from docket-bzn: also read check entries across review→try-it→publish, and bind evidence to the final published head (after closeout's documents commit and any base merge), not only the review-time head. Asked skills to cover both in sk-zss.3.
- 2026-12-19 user: Coordinator, 2026-12-19, from skills (sk-zss.3 final shape): review check entries are written when the verdict is reached, so try-it paths have them. publish writes a gate check for the head it pushes. When that head differs from the gated head, the entry adds optional "tested": "<40-hex gated head>" (gate checks only). Publish carries only under sk-mar's rule: after a clean base merge, the trees differ only in paths the documents commit wrote; otherwise it reruns the gates and writes a plain check. Docket may trust a check at the pushed head, or verify the tested→head step itself under the same rule.
