# Review: docket-nwi.30 round 2 (#488 repair)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.30/report-r2.md`, head `f428da1ca507d59580087143351c2a38f1bec705`.

Accepted.
- **Conflict resolution:** keeps main's design input in the cache key, the notice after the lock, the roster rule and the Dock badge. A cache hit replays no grants or notices.
- **Idle window:** 8 capacity polls with 0 rank recomputations, 0 ticket-file opens and 0 wait-history reads. Ranking costs 0.76 percentage points of one core, measured on the same build.
- **Tests:** a timestamp regression test that failed first, and nine focused slot tests.
- **Gate:** passed at the head.

Publishing waits: main at 29730edb fails `host_protocol_stays_in_forge` until docket-p9m.19.9 merges. Publish then merges that main. After merge: release docket-e7x.3's hold, close it, and mark owner instruction 4b2cabe9b7d2 done.
