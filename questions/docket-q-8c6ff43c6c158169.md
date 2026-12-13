---
{
  "id": "docket-q-8c6ff43c6c158169",
  "ticket": "docket-dnc.38",
  "title": "Go marks: build the .git store as plain files, and write the three-kinds rule into the spec?",
  "kind": "confirm",
  "options": [],
  "recommendation": "yes",
  "asked_by": {
    "name": null,
    "address": "t1"
  },
  "status": "answered",
  "created": "2026-12-13T21:44:35.942570626Z",
  "answered": "2026-12-13T21:48:38.920658109Z",
  "answer": "accept"
}
---

Follow-up to "Where should Go marks live?" (you asked whether it was a design flaw: yes, the spec put a live signal inside a tracked ticket file). Proposal: Go marks and the build limit move out of ticket files into small files under the repo .git/docket folder, one file per mark, written by atomic rename, read by every worktree, never committed. No SQLite: the data is dozens of entries, the files can be listed and fixed by hand, and it adds no dependency for the macOS port. The spec gains one rule: the record (tickets, questions, notes) is files in git; live steering (Go marks, build limit) is files in .git/docket; derived data (indexes, caches) may use a database later but must be rebuildable and is never the source of truth. Existing marks in ticket files are moved across once and the field is removed. Accept = I build it. Decline = tell me in chat what to change.

## Evidence
- "tickets/docket-dnc.38.md"

## History
- {"at":"2026-12-13T21:48:38.920658109Z","action":"accept"}
