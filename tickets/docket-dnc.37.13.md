---
id: docket-dnc.37.13
title: "Decisions gets a Go tab: tickets waiting for the owner's Go, with a count on each repo"
type: feature
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Go tab in Decisions with per-row Mark go and Not now, Mark all go, counts on every repo button and the command-line list; gate passes."
---

## Why
Owner, 2026-12-13: "things get lost easily after you file a ticket and it's just kind of dropped into the background and then I have to go and play easter egg hunt to try and find the new ticket and mark it go". He chose a Go tab in question docket-q-93ddea9e246364f5. Decisions then holds the three things only he can do: answer, approve, start.

## Acceptance
- [ ] A third Decisions tab, Go, lists the selected repo's tickets that are ready (or a stale claim) and have no Go mark and are not covered by an epic's mark, newest first
- [ ] Each row shows id, title, parent epic, when it was filed, and the first line of why; clicking the title opens the ticket in the reading
- [ ] Mark go on the row sets the mark (owner path, the store) with a receipt and Undo; Not now hides the row until the ticket changes, kept as live steering in the git folder, never in the ticket file; a Show hidden toggle brings them back
- [ ] The tab's count sits beside its label, and a third count joins the two on every repo button, so a repo with tickets waiting shows it without being opened
- [ ] Mark all go for the list, with the existing preview, confirm and Undo
- [ ] Empty state says nothing is waiting and how many are already marked
- [ ] `docket ready --unmarked --json` gives the same list from the command line; `ui state` reports the count
