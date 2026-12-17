# docket-8i6.4 design round: one more pass before the pin

Reviewed all 12. The two options read clearly and nothing overlaps; fix these before I pin:

1. **Realistic text (brief requirement, not met).** Six active epics, not five, with names near 90 characters on at least two; thirty or more tickets across them; Work approvals body text at real length (Why now, Touches and Leaves alone of 1–3 sentences each, as real tickets have, not "Sorting."). Keep `docket-dnc.37.17` somewhere visible.
2. **Names, not terminal addresses.** The owner never sees `t42` or `t17` anywhere else; today's line says `Coordinator: docket`. Show the coordinator by what it covers: `Repo coordinator`, `Coordinator: Search archived projects`, and in chips `Repo coordinator`, `Own coordinator · live`, `Ended · repo coordinator covers it`, and so on. Pick one wording per state and use it in the chip, the line and Work approvals alike.
3. **Chip for the plain case.** An epic with no coordinator of its own currently shows `Repo t42` while an ended one shows `Covered by repo t42`; make the plain case read as covered too, or drop its chip and say in the report why it is clearer without.
4. **Conflict says what to do.** The conflict line and chip should say there are two coordinators for one initiative and offer the action (Focus each, or which one docket uses meanwhile per the spec's lifecycle table), not only "Conflict".
5. Same capture set and names; recheck overlap at full size; then send `[docket-8i6.4 images]` again.
