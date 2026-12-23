# Review: docket-nwi.40 (abandon through owner confirmation)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.40/report.md`, head `568a38d696bd83e0c38cc7dfdefaf4bbd966055d`.

Accepted.
- **How it works:** abandonment is an ordinary confirmation that the owner accepts with the existing Accept button. A protected sidecar record binds it to the build: the numbered brief plus the effective terminal. The window source is unchanged.
- **Commands:** `docket instruction abandon | list | outcome`. Each acceptance gets exactly one outcome, and reopening the question revokes it.
- **Tests:** refusals for a written "yes", a missing build, a duplicate and a reopen.
- **Old versions:** the 55b1b39a reader returns identical `question ls --json` bytes.
- **Gate:** passed at the head.

Publishing waits: main at 29730edb fails the gate until docket-p9m.19.9 merges.

After merge:
- Send the runner half (`instruct.py` and `go-state.py`, as in the report's "CLI and runner contract") to the skills coordinator t5c8.
- Add the three commands to docket-nwi.35's consumer contract once the runner adopts them.

2026-12-22 t5cg: accepted 2026-12-21 but never queued after docket-p9m.19.9 merged (#506): my miss. Queued now; publish merges main.
