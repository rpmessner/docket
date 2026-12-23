---
id: docket-nwi.34
title: "Slot grants that run out unused are invisible: show lapsed grants as a stall reason"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #542 as 039fa3aea8f4b74b023757be9b75b3c92b071c0d"
stage: "end"
---

## For you
When a slot grant runs out unused, you can see it: the window and `docket stalled` say which ticket's grant lapsed, how many lapsed, and that nothing was launched on them, instead of an idle queue that looks healthy.

## How to check
With a grant issued and no launch within its ten minutes: `docket stalled --json` lists the ticket with a lapsed-grant reason and the count of lapses for that project since its last start, and the window shows that as a stall reason on the project ("N grants ran out unused"), not only an empty running list with free slots. If the launcher recorded why it refused (see Details), the reason is shown beside it. A grant that is started in time shows none of this. Test with wait-history fixtures for one lapse, several lapses and a lapse followed by a start.

## Visual change
Yes

## Details
Reported 2026-12-21 from an owner chat on the Mac, at the owner's request. After docket 87e8c8a9 was installed there, `docket ready --go` reported pickup `granted` and the dispatch launcher of that machine accepted only `unclaimed`, so it refused every launch. In one project 8 grants expired unused; its coordinator then held 9 briefed tickets, and one build ran with 10 slots free. `docket capacity` showed that build as "Started without a slot grant". Nothing in the window said grants were being refused. The launcher side is being fixed in the skills repo (sk-h8c).

Docket records the lapse already (it frees the slot, returns the job to the line and pauses new grants to the project until the next capacity read). What is missing is showing it. Docket cannot see a launcher's error by itself: to show the reason, either `docket slot launch-failed` takes a reason the launcher passes, or the lapse is shown without one. The design round decides how the stall reads in the footer and the project row.
