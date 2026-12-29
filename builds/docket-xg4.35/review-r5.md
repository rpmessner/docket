# Review: docket-xg4.35 round 5 (Fitted cards and Copy icon)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-xg4.35/report-r5.md`, head `10d59bd59b83702df18c3aab0135f60ded26cb5a`.

Accepted.
- **Pictures:** all four crops match the owner's picks with 0 differing pixels (Fitted, and Copy icon picked in docket-q-a70c8b1920956c98), and the three Before crops match their published counterparts.
- **Inset:** the Pictures inset regression test stays at 16 px.
- **Tests:** the two new render tests failed first, and all 45 pull request button tests pass.
- **Gate:** passed at the head.
- **Rename:** the probe ID was renamed for the word scan, with no visual change.

Publishing waits: main at 29730edb fails the gate until docket-p9m.19.9 merges. Then one round: merge main, recapture the four crops at the new base (`Captured:` must name the new main), and gate once.

## Round 6

Coordinator t5cg, 2026-12-22. `report-r6.md`, head `c1c61210135ec5f3186b628a0e32d7b98748e16c`: a clean merge of main (f8e36412) with no feature edits. Recaptured; AE 0 against the picks. Gate passes. Accepted; pr.md rewritten for the current pick (docket-q-5e6800482e5fc443).
