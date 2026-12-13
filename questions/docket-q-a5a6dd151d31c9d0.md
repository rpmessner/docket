---
{
  "id": "docket-q-a5a6dd151d31c9d0",
  "ticket": "docket-dnc.24",
  "title": "Timeline: which triage actions?",
  "kind": "choice",
  "options": [
    "A: three buttons on the Timeline row",
    "B: one Triage button that asks the coordinator",
    "C: command line only for now"
  ],
  "recommendation": "A: three buttons on the Timeline row",
  "asked_by": {
    "name": null,
    "address": "t1"
  },
  "status": "answered",
  "created": "2026-12-13T21:56:02.468888251Z",
  "answered": "2026-12-13T21:58:59.577419897Z",
  "answer": {
    "pick": [
      "A: three buttons on the Timeline row"
    ]
  }
}
---

You set Go on docket-dnc.24. The Timeline itself is merged; what is left is acting on a stale ticket from it, and that needs your choice. Today the window writes only answers and Go marks; a triage action would be a new kind of write to a ticket. Options. A, three buttons on a Timeline row: Still wanted (adds a dated note, which resets idleness), Defer (sets status to deferred with a note), Close as stale (closes with the reason "stale", asks once to confirm). Each is a ticket edit the coordinator carries into the next pull request, like answers. B, the window only flags: one button, "Triage", which files a question to the coordinator listing the ticket; the coordinator proposes close or keep and you answer. No new write path, slower. C, command line only: `docket triage` lists stale tickets and takes the three actions; no window buttons yet. I recommend A, built after the Go mark store (docket-dnc.38) so the new edits follow the same rule about what the window may write.

## Evidence
- "tickets/docket-dnc.24.md"

## History
- {"at":"2026-12-13T21:58:59.577419897Z","action":{"pick":["A: three buttons on the Timeline row"]}}
