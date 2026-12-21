## Summary

Tickets: docket-u0h
Design: docket-u0h docket-q-9ab70292733a4a86 db82cdfd06cb6ba8c3c246b1450a27d1b2453fa88182a6bdc359eb456e277d0b As built

Visual change: docket-u0h/review-1198-dark: Results tab, review view
Visual change: docket-u0h/review-658-light: Results tab, review view
Visual change: docket-u0h/comment-1198-light: Results tab, comment view
Visual change: docket-u0h/next-658-dark: Results tab, next view
Visual change: docket-u0h/sent-back-1198-dark: Results tab, sent back view
Visual change: docket-u0h/accepted-658-light: Results tab, accepted view
Visual change: docket-u0h/unreadable-1198-light: Results tab, unreadable view

Research results come back to you for review before any follow-up work starts. A research build reports its notes, and you read them in place in a new **Results** tab in Decisions. You can comment on sections, then send them back with comments or accept them. Accepting has a next step: file tickets, discuss or park.

```text
docket review report <id> --note PATH…       # research build close-out; wayfinder:research tickets only
  → question kind review (owner-only verdicts; agents may add notes only)
  while results wait or are being revised:
    refused: docket new --discovered-from <id>, a ticket drawn from it starting, docket close <id>,
             other questions on <id>, doc path brief|plan for its children
Results tab (window)
  read the note in place · comment per section (drafts under <git common dir>/docket/review/)
  Send back with N comments → delivered to the build terminal
  Accept ▾ (file tickets | discuss | park) → closes the ticket, notifies the coordinator
```

There's no new ticket status or kind. Research is marked by the `wayfinder:research` label, and follow-ups use `discovered_from`.

## Evidence

Captured: 775bfab03940cfee1b79d73a29234ade7e54fbea 0dcda04a522495e7fff17a72582143b999405072

- **Pictures:** all seven views match the "As built" pick, using made-up data from a project called harbour.
- **Core tests:** 11, covering:
  - the review machine table;
  - the fold;
  - fail-closed records;
  - owner-only verdicts;
  - signed replay;
  - readable notes;
  - drafts.
- **CLI end-to-end:** 7 tests, covering:
  - report;
  - follow-up waits for Accept;
  - questions wait only under review;
  - children wait;
  - close only through Accept;
  - the build reads send-back comments;
  - agents can't finish a review.
- **Window:** click-driven seam tests check the Results tab, comments, Send back and Accept against the records.
- **verify-merge:** passes with both policies.
  - linked model: 10,080 states, 0 mismatches;
  - receipt cases: 51, 0 mismatches;
  - file sets: 441 and command checks: 137, 0 discrepancies.

  The approval closure now explores the review kind and its four actions.
- **Not verified:** no real Herdr delivery. The sent-back and accepted receipts use test setters.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** one-way once used. After the first `docket review report`, docket versions from before this change refuse the question list, including the window on work_mac. Update every machine before the first report.

**Blast Radius:** questions, ticket writes

- **Guard review needed:** `docket guard paths` gains `docket/review`. Its guard review is dot-1kz, filed by dotfiles.
- **Dispatch wiring:** the research close-out in dispatch is skills sk-a8h. Both start after this merges.
- **Follow-ups filed:** docket-2tn (count waiting reviews in the badges) and docket-bvz (Esc and Ctrl-Enter in the composer, held on this ticket).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
