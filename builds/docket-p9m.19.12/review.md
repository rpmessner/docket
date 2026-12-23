# Review: docket-p9m.19.12 (collision claims never release)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-p9m.19.12/report.md`, head `1d1824b763b6b5c57403378a66908c9def05a162`.

Accepted. The rule: release on ticket closed or a recorded retire (Retiring design tip, or a final end with retire evidence), once Git, forge and Herdr show no build, and only when the last Started is in the journal prefix read before Git. New starts and after_pick builds share it. The fail-closed fixtures and the race test failed first, and the collision model and seeds pass, as does the gate. The scope widened to two CLI files, with my approval. Publishing ahead of the rest of the queue for the Mac project beta. Mac follow-up after install: compare the six waiting tickets; older unmarked rounds need a dispatch backfill.
