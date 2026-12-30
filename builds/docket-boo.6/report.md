# docket-boo.6: Home work table

Commit `43aee36b` builds option A. Home shows nested epic progress and standalone work in the owner's project order. The work table uses the same ticket states and blocker groups as the lanes. Epic actions open the existing confirmations. Landed stacks Today above Yesterday, with the latest five Git closures per day and a control to show the rest.

**Verified:** The full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed. `docket check` returned zero errors. In private Sway, the forge stub reported a merge while the ticket stayed open: Home showed “Merged, not closed” in Finishing up. Closing and committing the ticket moved it to the top of Today and raised the count from 8 to 9. No live GitHub merge was performed. Merge detection uses the forge's 50 most recent outcomes.

**Try it:** Open Home (`docket ui send home`), choose All projects, and scroll below the lanes. Open a finished epic's ⋯, choose Close epic, and cancel. In Landed, choose Show more for a day with more than five tickets.

[Five before/after pairs](evidence/manifest.json) · [Work table](evidence/other-work-after.png) · [Merged but open](evidence/merged-unclosed-transition.png) · [Closed and landed](evidence/closed-landed-transition.png). The paired shots use normal builds, the same fictional fixture, and the same 1600 × 1220 light-theme setup in private Sway.

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 43aee36beceb924896bb03a2c0de958f972290bc
