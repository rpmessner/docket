# Review: docket-1xt (fake-program ETXTBSY race)

Coordinator t5cg, 2026-12-22. Report `report.md`, head `1131af9a684d7cb4df9ed35e453f4f1369f6ac5d`.

Accepted. Same ordering as docket-hkf, with the write in a child shell, which also fixes the fork-inherits-writer race. Failures went from 2/50 (dev) and 6/50 (release) to 0/50 on both. Tests only, and the gate passes. Writers outside scope are filed as a follow-up.
