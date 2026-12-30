# Triage build report — wait count

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 d692e41f94775471fd8900c9921519dfbff7b16a

The east pier waits for seven tickets. Three rows show the current causes; their badges count tickets held up by each cause, not the tickets included in the strip’s total. The other four upstream tickets are the mooring epic’s children. The strip now says **“and 4 other tickets.”** It counts distinct upstream tickets not represented by a reason row; members of a displayed cycle count as represented. No changes to ordering, blocker traversal, or approval rules.

**Try it:** Open **Triage**, select a First ticket with dependencies behind its immediate blockers, and look below the **Waits for** reasons in the selection strip. On a narrow window, scroll the strip if needed.

**Evidence:** Recaptured [all four pairs](evidence/manifest.json) from current `origin/main` and the build above using the same fresh Harbor/Beacon fixture. See [the updated strip](evidence/triage-tab-head.png), [narrow with the strip scrolled](evidence/extra/narrow-waits-scrolled-head.png), and [the cycle example](evidence/extra/cycle-head.png). The rendered regression failed without the disclosure and checks both a three-ticket chain with one unlisted dependency and a one-ticket chain with none. The full `scripts/gate.sh` passed on the captured head (exit 0, 561 seconds), as did `docket check`. Scratch windows are closed.

See [report-r2](report-r2.md) for the rest of the Triage build, including the timing measurements and Undo verification.
