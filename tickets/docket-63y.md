---
id: docket-63y
title: "After a merge, docket pull show reads approved:false, and a pull request with an older headless approval plus a new one is refused by closeout"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: ["docket-fq7"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "pull show JSON names its store (approval_store) and the spec says what it reports after a merge (no live lookup; approved unchanged); the two-approval case is a test; check --clean-closed is documented for coordinators in help, --skill and the warning; gate exits 0."
---

## Reported by the dotfiles coordinator, 2026-12-14 (facts only)
- After merge, `docket pull show <url> --json` prints approved:false for dotfiles pull requests 81 and 83, although each has an answered approval whose head equals the merged head.
- Pull request 81 also has an older approval with no head (written before fq7 was installed). The skills closeout retire step refused its ticket with 'need an answered accept'; pull request 83 (one approval, with head) was accepted.

## To decide and check
- Is approved:false after merge intended (nothing left to merge) or should a merged pull request report that it was approved at its merged head? Say which in the spec and in the JSON (a separate key is better than overloading approved).
- Reproduce the two-approval case (headless first, then one with a head) in a test at the question store seam: which record does each reader pick?
- Tell the skills coordinator what closeout should read.

## Acceptance
- [ ] Both cases are tests; the spec states the answer; JSON documents it

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Skills coordinator, 2026-12-14: the closeout refusal is a skills bug (it required exactly one approval record per URL) and is fixed in skills pull request 75. Closeout never reads docket pull show. What remains for docket: decide and document what pull show reports after a merge (only read before merging, for watch-only repos). Lower priority than first reported.
- 2026-12-14 user: Also document 'docket check --clean-closed <id>' in check --help and --skill: coordinators run it in the main checkout for tickets already closed there (reported by the skills coordinator, who could not tell whether an agent may run it).
