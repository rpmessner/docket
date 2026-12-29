# Review: docket-5qz

Coordinator t805, 2026-12-25. `report.md`, head `f0e913ae`. Accepted.

- Recommendation: keep tickets beside the code; cut volume and delay inside today's layout first (`records_merge = true`, fewer committed build records); option B (an orphan `records` branch checked out at `tickets/`) only if records still wait too long.
- Trial rerun by the coordinator in a scratch directory: all nine steps reproduce, including the same-line conflict stopping with the local commit kept, different tickets never clashing, a code PR carrying no ticket files and the go-back merge keeping history.
- The script touches only its scratch directory and a local bare origin there.
- Accepted gaps: conflict question flow, lock contention, offline behaviour and the real guards against a nested `tickets/` repository are unverified, marked [I] in the note. Some figures come from the ticket text, not re-measured.
- Docs and one script only. Gates: gate.sh ok. Publish reruns it.
