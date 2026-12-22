# Review: docket-p9m.19.8 (pull observation lock and error reporting)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-p9m.19.8/report.md`, head `f689e519c170ac794bb25cfc84e32e882de324e8`.

Accepted.
- **Lock:** recording a pull observation waits up to the existing two-second lock wait instead of failing at once when another handle holds the lock.
- **Errors:** a failed recording names the repository on stderr.
- **Tests:** the busy-lock test failed first, then passed 30 runs in a row under load.

`pr.md` is written. Its gate was blocked by main's forge boundary failure, now fixed by pull request 506. Next: publish, which merges main and gates.
