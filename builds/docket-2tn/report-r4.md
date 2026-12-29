# docket-2tn: Counted

One open question plus one waiting research review now shows **2** on the project badge and the Decisions total. Accept returns both to **1**. Questions stays at **1**, and the `Results · 1` button above the queue disappears when you return after accepting the last review. A project badge with only a review waiting opens Results; other badge destinations keep their priority.

Design: docket-2tn docket-q-212feb14d3832d0a 2ad41063fa89d21dc7f4427980bd053289f90f131e75a9ce8bb2931e7c8c3f9d Counted

Visual change: docket-2tn/project-badge-1198-dark: The project badge reads 2 instead of 1 with a review waiting.
Visual change: docket-2tn/show-decisions-total-1198-dark: The total beside Show decisions reads 2 instead of 1 with the desk hidden.
Visual change: docket-2tn/project-badge-658-light: The project badge reads 2 instead of 1 with a review waiting.
Visual change: docket-2tn/decisions-tab-total-658-light: The Decisions tab reads 2 instead of 1 with a review waiting.

## Evidence

Captured: 9da5efc5811d919e5dd25fa582dfe23b8ec46847 8776b1a767390ec955e7d2e39823fe23df1c98cc

[Manifest](evidence/manifest.json): four pairs, eight distinct PNG files. I built both revisions and ran the same fictional Harbour fixture in private headless Sway at 1198 × 800 dark and 658 × 800 light. The final evidence uses the approved crop and scale. It does not show a Review desk tab bar. In the full-window checks, Accept recorded the review as accepted and left the ordinary question open. Back to the queue removed the Results button. No scratch windows were left running.

### Differences from the picked pictures

None. `magick compare -metric AE` reported:

| After compared with the picked picture | Differing pixels |
| --- | ---: |
| `project-badge-1198-dark` | 0 |
| `show-decisions-total-1198-dark` | 0 |
| `project-badge-658-light` | 0 |
| `decisions-tab-total-658-light` | 0 |

## Review notes

- **Standards — ready.** Reviewed the Counted diff against `9da5efc5`. One filter defines waiting reviews for the Results queue and badges. The merge commit `8776b1a7` resolved the ticket file to main’s exact version. No new state machine, lint suppression, or dependency. `docket check` reported valid with no errors; `git diff --check` passed and the worktree is clean.
- **Spec — ready.** The original regression showed 1 instead of 2 while waiting. On the final head, 13 Results tests and 22 Review desk tests passed. They cover review-only routing, question-first routing when both wait, the hidden Decisions count, and removal of the Results button after Accept. All four final After images match the owner’s pick. No open findings.
- **Risk — not triggered.** No Counted changes to persistence, wire formats, public APIs, shared configuration, or concurrency. Accept exercised the existing write path in disposable repos only.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2tn --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0 on `8776b1a767390ec955e7d2e39823fe23df1c98cc`: `check_gate docket-2tn: ok`; `gates feat/docket-2tn-count-reviews: ok`. The [receipt](gates.json) names the tested head and the cached ref `83131006` at gate time. The capture base remains the merged `9da5efc5`, as instructed. The earlier `d67cfd3d` gate also passed with the coordinator’s extended outer timeout of 7500 s and `--gate-timeout 7200`; it is not the final receipt.

## Try it

Native window; no devserve unit, URL, database, or browser walkthrough/video. The capture script seeds its own scratch checkout and clicks Accept. From `~/dev/utils/counted`:

```sh
python3 .pi/counted-capture.py after .pi/counted-after-target/debug/docket /tmp/counted-try --only 658 light
```

Open `/tmp/counted-try/waiting-658-light/after.png` and `/tmp/counted-try/queue-after-658-light/after.png`. Check Harbour and Decisions at 2 before Accept and 1 afterward, and Questions at 1 in the remaining queue.

Remaining: coordinator publication only; no push from this build. Round-4 terminals `t5zz`, `t600`, `t60t`, `t637`, `t647`, `t70z`, `t710`, `t711` all exited.
