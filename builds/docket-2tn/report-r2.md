# docket-2tn: Counted

One open question and one waiting review now read **2** on the project badge and the Decisions total. Accept returns both to **1**, clears the Results badge, and leaves the Accepted receipt visible. The question still counts once. If only a review waits, clicking the project badge opens Results. The badge keeps its existing destination priority when other work waits.

I merged integration tip `5ee53984` at `9fef982c` and kept the new Needs you ledger badge on its existing non-review count at `2cd50010`. Later tip merges did not change the Counted diff. The coordinator pinned the integration tip at `b6c30477`; the final merged head is `afc48271`. The original feature is `903c5a80` with the test lint follow-up `ae89b31c`. No push or PR.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 afc482715dae4e73e9a75f3fb81095529acb2525

[Manifest](evidence/manifest.json): all ten approved keys, 20 native PNGs in `evidence/compare/`. Both revisions ran the same private Harbour fixture in headless Sway at 658 × 800 and 1198 × 800 in dark and light. I checked all ten pairs against the approved pictures. After the later tip merges I recaptured all pairs and verified that the badge and receipt regions were pixel-identical to the reviewed captures. Every Accept click recorded an accepted review and left the ordinary question open. Both revisions correctly show the same counts in the accepted pairs: only the waiting totals changed.

- **658 px:** Harbour and Decisions show 2 while waiting and 1 after Accept; Needs you stays at 1.
- **1198 px split:** Harbour shows 2 while waiting and 1 after Accept. No Decisions total on the split strip.
- **1198 px with Decisions hidden:** Harbour and the badge beside Show decisions both show 2.

### Differs from the pictures

The new integration tip puts local Questions inside the **Needs you** ledger. The strip shows Needs you and Results, not the older individual tabs. The coordinator confirmed that the ledger badge stays at **1** in this fixture: reviews count in the project and Decisions totals, not in the ledger. Pairing and the status footer look different from the older mockups on both current revisions. Fixture timestamps and the Board activity glyph can vary.

The aggregate pills match the approved size, placement and palette. The note and Accept keep their prominence, and the receipt signals what changed without relying on color. No new findings in hierarchy, composition, typography, color, density or affordance. No brand reference or forced-colors check; remote layouts were not captured.

## Review notes

- **Standards — ready.** Reviewed the branch diff against `b6c30477`; it is unchanged from the review against `5ee53984`. The existing Results filter, badge renderer and navigation are reused. No state machine, dependency or lint suppression added. The first round's Clippy finding was fixed in `ae89b31c`.
- **Spec — ready.** First red: both aggregate badges were 1 instead of 2. Routing red: after counting, the review-only click still sent the user away from Results. Current-tip red: the aggregates showed 2 but the ledger badge incorrectly also showed 2. The final isolated Results run passed all 12 tests, including the 658 and 1198 px layouts, both palettes, Accept, the hidden-pane total, and the question-first destination when a question also waits. No open findings.
- **Risk — not triggered.** No persistence, wire format, public API, shared configuration or concurrency changed. Native Accept exercised the existing save path against the scratch fixture only.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2tn --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Previous merged heads `4bd95199` and `8f7f94aa` also passed their full gates. The first of those used a private runtime and removed live `hc` from PATH. The final gate uses the project’s test isolation fix from `docket-nwi.31`. `docket check` is valid with no errors and unrelated warnings. `git diff --check` passed.

Exit 0 at `afc482715dae4e73e9a75f3fb81095529acb2525`. Output: `check_gate docket-2tn: ok`; `gates feat/docket-2tn-count-reviews: ok`. The [gate receipt](gates.json) matches the pinned base and captured head. `docket check` reported valid with no errors, `git diff --check` passed, and the worktree is clean.

## Try it

This is a native window, not a registered devserve app. No preview unit, URL, database, browser walkthrough JSON or video applies. To replay the 658 px case on this machine, run from `~/dev/utils/counted`:

```sh
python3 .pi/counted-capture.py after .pi/counted-after-target/debug/docket /tmp/counted-try --only 658 dark
```

The script seeds a disposable Harbour checkout and clicks Accept in an isolated headless window. Open `/tmp/counted-try/waiting-658-dark/after.png` and `/tmp/counted-try/accepted-658-dark/after.png`. Harbour and Decisions go from 2 to 1, Needs you stays at 1, and Results loses its badge. The scratch windows exit after capture.

Follow-up terminals (all exited): `t557`, `t55c`, `t55d`, `t55f`, `t55h`, `t55m`, `t55p`, `t55q`, `t55r`, `t55w`, `t55x`, `t562`, `t568`, `t56f`, `t56q`, `t57d`, `t57f`, `t588`, `t58c`, `t59w`, `t5b1`. Original round terminals: `t3s6`, `t3s9`, `t3sf`, `t3sj`, `t3sm`, `t3sp`, `t3ss`, `t3st`, `t3sw`, `t3sy`, `t3sz`, `t3t1`, `t3t3`, `t3t8`, `t3t9`, `t3tt`. No child agents.

Publication remains with the coordinator. Per the brief, publish the 20-image evidence only once `docket-xg4.38` lands.
