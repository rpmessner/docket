---
id: docket-p9m.22
title: "Open pull requests docket cannot approve are missing from the Pull requests screen"
type: bug
status: closed
priority: 1
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #551 as 12a3e884b5b9b9441368d36cc25cfe5bd1bb49d2"
stage: "end"
---

## For you
Every open pull request on a project's remote shows on the Pull requests screen, including ones docket did not open or cannot approve. One it cannot approve says why in plain words (not opened by docket, targets main rather than the work branch) and what you can do with it, instead of being absent.

## How to check
With a pull request open on the remote from a branch docket has no record of, or one that targets a branch other than the work branch: it appears on the Pull requests screen with its title, branch, target and the reason there is no Approve, and a link to open it on GitHub. The needs-you counts say whether such rows are counted. Today's case: pull request 416 (`chore/docket-main-again` into `main`) is open and conflict-free on GitHub and appears nowhere in the window; `docket pull show` answers `unrecorded` for it.

## Visual change
Yes

## Details
Owner, 2026-12-21: "that's a bug/gap in process if we have a bunch of open PRs hanging out on the remote and i have zero visibility through docket".

Cause, read from the code at 87e8c8a9: a pull request is admitted only when `allows_pull` passes (`crates/docket-core/src/pull/receipt/store.rs`): its head branch must be recorded (`is_recorded`) and its base must be the work branch (`allows_target`), except the closing pull whose head is the work branch itself (`is_epic_close` in `crates/docket-core/src/pull/rules.rs`). Anything else is dropped rather than shown as not approvable.

To decide in the design round: where these rows sit (same list with a reason, or a separate group), whether they count toward needs-you, and what the row offers (open on GitHub only, or also a way to record it). The approval rules themselves do not change: such a row never gets Approve by being shown.

Process half, for the coordinator side: a coordinator that opens a pull request outside `closeout.py publish` leaves it unrecorded. Whether such a pull request should be refused, or recorded at creation, is part of this ticket's answer.

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg: design round reported (builds/docket-p9m.22/report.md); question docket-q-04b6773ee365183b. Why #416 was missing: the owner's Pull requests route lists only pulls where Pull::waiting is true, which excludes Unrecorded and OtherTarget; grouped_pull_cards already renders those sections but that route never calls it. Process half, the build's recommendation: refuse a coordinator-created pull request outside closeout.py publish for docket-managed work, rather than recording out-of-band ones automatically.
