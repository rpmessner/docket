# Review: docket-nwi.43 (refuse 'Yes: words' visual answers)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.43/report.md`, head `185b2edd97267b40003bbe8532a7c5fbaf17d7c4`.

Accepted, pending a full gate.
- **The check:** `docket check`, `update --body` and `new` name the ticket and say to write Yes or No alone when an answer adds text on the same line.
- **Unchanged:** Yes, No and Specified with quoted lines.
- **Tests:** the three refusal tests failed first, and 15 of 15 pass.
- **Existing tickets:** one would now be refused (docket-yvy); it was repaired in the main checkout.

The gate stopped only on main's known forge boundary failure. After docket-p9m.19.9 (pull request 506) merges: merge main, gate once, publish.
