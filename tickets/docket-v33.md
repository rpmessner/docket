---
id: docket-v33
title: "Delete the code behind other machines and pairing"
type: chore
status: closed
priority: 2
parent: null
blocked_by: ["docket-tec"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #703"
---

## For you
Docket gets smaller: the code that served and read other machines, paired windows and signed approvals between them is deleted. Nothing you can see changes.

## How to check
1. The remote, pairing and signed approval modules, commands and tests are gone, and nothing refers to them.
2. The full checks pass, and approving a pull request here works as before.
3. The skill text and README no longer mention other machines or pairing.
4. Saved pairing files on a machine are left where they are and ignored.

## Visual change
No

## Details
About 23,000 lines on origin/main, tests included, counting the window part removed first: `docket-window/src/machines*` 11,500, `docket-window/src/pairing*` 1,800, `docket-core/src/pull/signed*` 5,300, `docket-core/src/remote*` 3,100, and about 2,000 in `docket-cli`. Check each caller before deleting. The ordinary Approve and the merge guard's exact-commit check must not change. Ask the skills coordinator whether anything calls the remote commands before removing them.

## Notes
