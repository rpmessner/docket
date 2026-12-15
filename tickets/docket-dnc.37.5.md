---
id: docket-dnc.37.5
title: "Project picker for 20 projects, and All projects decision queues"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["docket-dnc.37.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Searchable project picker with pins and All projects for Questions and Pull requests; decisions route by checkout path; gate ok on merge with c6b56b3"
---

## What to build
Slice 4 of concept B. The row of repo buttons becomes a searchable picker with pinned projects and visible badges; an All projects scope shows questions and pull requests from every project in the decision pane.

## Acceptance
- [ ] The picker holds 20 projects without overflowing: search by name, pinned projects one click away, question and pull request counts visible per project
- [ ] All projects scope: the decision pane lists every project's questions and pull requests, each row naming its project; answering and approving work from there
- [ ] Changing scope does not silently replace a decision the owner has open: an open drawer or card for another project is closed with a visible reason or kept until dismissed
- [ ] Ticket views say what they show under All projects (spec to decide: per-project only, or combined)
