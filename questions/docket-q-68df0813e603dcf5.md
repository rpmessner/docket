---
{
  "id": "docket-q-68df0813e603dcf5",
  "ticket": "docket-dnc.12",
  "title": "Turn on the merge approval rule?",
  "kind": "confirm",
  "options": [],
  "recommendation": "yes",
  "asked_by": {
    "name": null,
    "address": "t1"
  },
  "status": "answered",
  "created": "2026-12-13T07:43:15.54074193Z",
  "answered": "2026-12-13T17:24:17.147985774Z",
  "answer": "accept"
}
---

The hook that blocks 'gh pr merge' without an accepted docket question naming that pull request is built and switched off (dotfiles pull request 18, not merged yet). After that merges, switch it on by creating ~/.config/docket/require-merge-approval? It guards agent sessions' literal commands only; you merging on GitHub yourself is unaffected.

## Evidence
- "docket-dnc.12"
- "https://github.com/rpmessner/dotfiles/pull/18"

## History
- {"at":"2026-12-13T17:24:17.147985774Z","action":"accept"}
