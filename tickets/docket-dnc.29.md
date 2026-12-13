---
id: docket-dnc.29
title: "Window: count badges on repo buttons and the Questions button for questions waiting"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #46; Ryan: 'look good'; badges cleared when he answered"
---

## What to build
Ryan, 2026-12-13: "it'd be nice to have like a little circled number in the corner of the tabs for things that have open questions, like a hint to let you know that a non-active window is asking you questions".

Each repo button in the top bar shows a small circled count of questions waiting on Ryan in that repo, including repos that are not the one on screen. The Questions button in the bottom bar shows the count for the current repo.

## Acceptance
- [ ] A repo with questions waiting shows its count on its button while another repo is selected
- [ ] The count changes within a couple of seconds when a question is asked or answered from the command line
- [ ] Zero shows no badge; counts over 9 show 9+
- [ ] Set-aside questions are counted the same way the Questions heading counts them
- [ ] Ryan sees a badge appear on a repo he is not looking at when an agent asks a question there
