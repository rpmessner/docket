# docket-2tn: Counted recapture

Captured: 679b574191c8939b34a607dca786712578865c73 e75cae35900e9f1aa00386a05a737811dad89d83

Merged cached `origin/main` without conflicts using `chore(docket-2tn): merge main into feat/docket-2tn-count-reviews`. No code edits. Replaced the four Before/After pairs and rewrote [the manifest](evidence/manifest.json) without changing its keys or file names.

## After pixel differences

`magick compare -metric AE` reported zero for every new After against both the previous accepted evidence and the owner's picked PNG. There are no differing pixels to attribute to main. Each new Before also matched the previous Before.

| Change key (`docket-2tn/…`) | After vs. previous accepted | After vs. owner's pick |
| --- | ---: | ---: |
| `project-badge-1198-dark` | 0 | 0 |
| `show-decisions-total-1198-dark` | 0 | 0 |
| `project-badge-658-light` | 0 | 0 |
| `decisions-tab-total-658-light` | 0 | 0 |

## Evidence

Built `docket-cli` at both captured SHAs with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 … cargo build --locked -p docket-cli`. A first comparison exposed identical binaries from reusing one Cargo target across the two source trees. I discarded that After capture, rebuilt HEAD with the worktree's separate `target`, and confirmed distinct binaries before recapturing.

Ran the unchanged `.pi/counted-capture.py` with the fictional Harbour fixture in private headless Sway at 1198 × 800 dark and 658 × 800 light. Applied the existing crops and Catrom 300% resize; the crop procedure also reproduced the previous PNGs exactly from their previous raw frames. Verified all eight published-path files against staged outputs and reran AE against the picked images at the published paths. The full-window checks exercised Accept at both widths: the scratch store recorded `accept`, the ordinary question stayed open, and the returned queue showed Questions 1 without a Results button. At 658 px the Harbour and Decisions counts both returned to 1. Capture terminals `t777`, `t77c`, `t77m` exited; the script confirmed window teardown in its private Sway and no capture runtime directories remained.

## Review notes

- **Standards:** No new Counted findings. The topic diff against the merged main shares one waiting-review filter and adds no lint suppression or dependency. `git diff --check HEAD^2...HEAD` passed and the worktree is clean. The wider brief-base diff includes Markdown hard-break whitespace already on main, outside Counted. Offline `docket check` returned valid with no errors (29 warnings).
- **Spec:** No new findings. All four waiting-count crops match the pick, and the live Accept checks leave the ordinary question alone. The previous review covered review-only routing; this round did not rerun its dedicated tests.
- **Risk:** No Counted changes to storage, wire formats, public APIs, shared config, or concurrency. The fixture used the existing Accept path in disposable repositories. Unrelated main changes are outside this recapture review.

## Final gate

Not run, as directed for round 5. Publication and its gate remain with the coordinator. Nothing pushed.

## Try it

Native window; no devserve unit, URL, database, or browser walkthrough/video. From `~/dev/utils/counted`, run `python3 .pi/counted-capture.py after target/debug/docket .pi/counted-r5-try --only 658 light`. The script seeds and uses a disposable repository. In `waiting-658-light/after.png` Harbour and Decisions read 2; in `queue-after-658-light/after.png` they read 1 and Questions 1 remains without a Results button.
