# docket-boo.6: Home work table after Triage merged

Merged `origin/main` at `57b6eaf5` without conflicts. Home keeps #671’s shared blocker-target read, and the work table still gets its state and reasons from the lanes. The round 2 split between **Epic ticket** and **Child work** is unchanged.

**Verified:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed. The rendered Home test matched the epic ticket’s On deck status and found five distinct blocked tickets. The Triage tests also passed. `docket check` returned no errors.

**Evidence:** [Five matched pairs and eleven extras](evidence/r3/manifest.json). Both sides use normal builds, fresh copies of the same fictional fixture, and the same private Sway, Herdr stub and forge stub. The 1600 × 1320 light overview has pixel-identical lanes before and after. The extras include the [five held tickets](evidence/r3/five-held-proofs.png) and show the fixture ticket [merged but open](evidence/r3/merged-unclosed-transition.png), then [first in Landed after close](evidence/r3/closed-landed-transition.png). No live forge action was taken.

**Try it:** On this build, run `docket ui send home` and choose All projects. Compare an On deck epic with its **Epic ticket** line below, then expand a Blocked group to compare its tickets with the work table.

Captured: 57b6eaf58054de4c4b24e371c99c32762b642eb3 0b8da7c77641133c1223afabf4692f40643f9746
