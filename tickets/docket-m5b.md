---
id: docket-m5b
title: "Coordinators are not told to start or merge work foreman is running"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #686: only foreman gets start and merge notices for work it runs"
---

## For you
When foreman is running a ticket, only foreman is told to start it and to merge it. The coordinator no longer gets the same messages, so the work cannot be started or merged twice.

## How to check
1. With foreman connected and offered a ticket, the coordinator gets no "Slot granted" message for that ticket.
2. Approve that ticket's pull request: foreman gets the approval and the coordinator does not get "[docket pull] Approved".
3. With foreman not connected, or for a ticket a coordinator is building, the coordinator gets both messages as today.
4. If foreman disconnects or refuses a ticket before starting it, the coordinator is told, so the work is not lost.

## Visual change
No

## Details
Seen in the first real foreman trial on 2026-12-29 (note on fm-2hj, finding 2): the foreman coordinator received "Slot granted: fm-f9n" and "[docket pull] Approved" for PR 56 while foreman held the run.

Slot notices are written in `crates/docket-core/src/slots/notice.rs` and `crates/docket-cli/src/capacity.rs`; the foreman connection is `crates/docket-cli/src/connect.rs`. The cause has not been traced.

The owner answered "Second trial" on fm-q-ad8eca7f3b7683e5, which says to fix this before a second foreman trial.

- [ ] Tests cover both messages with foreman holding the run, and with no foreman

Spec: `docs/specs/foreman.md`

## Notes
