---
id: docket-lqi.9
title: "macOS H: date notes in local time"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-15
close_reason: "Merged in pull request 209. tests::note_dates_match_local_date passed on a hosted Mac (GitHub Actions run 49595075309, full macos.yml, on the docket-lqi.23 branch which contains this change)."
---

M8. Compare note creation with BSD date across a timezone rollover.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
