# Ticket breakdown: one coordinator per initiative

Spec: docs/specs/epic-coordinators.md (approved, docket-q-627a332bc926d3c7). Pack: docs/specs/epic-coordinators.design.md.

docket-8i6 becomes the epic. Every child goes to Backlog for your Go. Numbers are decision numbers in the spec.

| # | Repo | Ticket | Blocked by | Delivers |
| --- | --- | --- | --- | --- |
| 1 | docket | Scoped coordinators and queues | none | The `scope=<epic>` label is read as part of coordinator identity (9). Per-scope conflict (9). Top-level epic resolution and one coverage snapshot. `ready --go --scope` and `stalled --scope`, with unscoped output byte-identical (12). |
| 2 | docket | Notices go to the initiative's coordinator | 1 | Routing table (10). A move changes later notices but not a running build (11). Merged never goes to the merger. Approved is information only for the initiative. Direct answers to a running asker are unchanged (22). Fake-Herdr acceptance checks. |
| 3 | docket | Notices are never dropped | 2 | When no coordinator is reachable, the notice is kept as pending, shown as undelivered, survives a window restart, and is delivered once to the next reachable coordinator (18). |
| 4 | dotfiles | Scoped sessions cannot merge | none | The merge guard refuses `gh pr merge` from a session labelled with a scope. Guard tests (17). |
| 5 | skills | Scoped launch, queue and stop checks | 1 | The launcher takes `--scope`, labels the coordinator, and refuses a build spanning two initiatives (21). `go-state.py`, `stalled-go.py` and `recorded-asks.py` hold a coordinator to its own scope. Orient reports coordinators by scope (16). Start and capacity are checked again at registration. |
| 6 | skills | Merge queue and shared checkout lock | 2, 4, 5 | Handover to the repo coordinator. First approved, first merged. A pair that fails together is rechecked in order and the first breaker is sent back (13, 20). The repo coordinator retires builds whose coordinator is gone and does their README pass (19). One repo-wide lock around close-out and launch Git work in the main checkout (14). `global.md` says Global merges only for repos with no coordinator (23). |
| 7 | docket | Window: coordinator line follows the selected initiative | 1, 2 | Labelled `design`: a mockup round and your pick come before the build (15). Focus, Start, Resume and Ended for the selected initiative's coordinator, and which coordinator covers each initiative. |

Done when: all seven are merged; README pass. Your trial: start a coordinator for one real initiative, approve work under it and under another epic, and see each report arrive at the right coordinator and the merge made by the repo coordinator.

Parallel at once: 1 and 4. Then 2 and 5 after 1. Then 3, 6 and the mockup round of 7.
