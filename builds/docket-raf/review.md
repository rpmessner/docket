# Review: docket-raf (step hides an update precondition)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-raf/report.md`, head `62c5ba0ec313a43b05a8d841cfc4f9ed8f685645`.

Accepted, pending a full gate.
- **The check:** `docket step create` refuses an opening update precondition when the step has no actions and no `--copy`, with the ticket's exact text. It runs only on creation, and nothing is saved.
- **Tests:** the refusal test failed first, and all 9 step tests pass.
- **Command replay:** the incident's exact instruction, accepted by the installed CLI, is refused by the new one.

The gate stopped only on main's known forge boundary failure. After docket-p9m.19.9 (pull request 506) merges: merge main, gate once, publish.
