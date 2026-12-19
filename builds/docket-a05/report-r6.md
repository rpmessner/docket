# docket-a05 report, round 6

Status: **complete**. All five manifest pictures were retaken at the current tip and head. No code changed, nothing was merged, and the gate was not rerun.

## What changed

- Nothing in the branch. HEAD is still `3be1987ca3857cc6035290e125928ec8c37c15f9` with a clean tree.
- The integration tip is still `d84186e2ec45ce344b73c60c5e71c6914c0af9fa` (fetched this round) and is already in HEAD, so there was nothing to merge.
- The ten manifest files in `evidence/` were replaced with this round's captures.

## Evidence

Captured: d84186e2ec45ce344b73c60c5e71c6914c0af9fa 3be1987ca3857cc6035290e125928ec8c37c15f9

**How they were taken:**
- Befores come from a fresh build of the tip (`git archive d84186e2…`).
- Afters come from fresh builds of HEAD `3be1987c` with a clean tree.
- Same sandbox and names as before: my own headless sway, `env -i` with isolated XDG dirs and updater root under `revisionmarker/target/a05`, the made-up repo `repo`, and made-up revisions A (`abc1234…`) and B (`def5678…`).
- Each state was reached the real way and confirmed with `docket ui state` before the shot:
  - **CLI newer:** window A at generation 1, then B installed over it with receipt (B, 2).
  - **Window newer:** window A at generation 3, receipt (B, 2).
  - **Unknown:** a build with no revision.
- Cards were opened with real pointer clicks.

**Manifest** (`evidence/manifest.json`, names unchanged; all ten files verified by hash against the fresh captures). Diff = pixels that differ from the approved picture (6% fuzz):

| change | after vs approved | what differs |
|---|---|---|
| docket-a05/marker-rest-dark-1198 | 0 | exact |
| docket-a05/newer-dark-1198 | 164 | header text anti-aliasing (sub-pixel), card corner edges |
| docket-a05/newer-dark-658 | 54 | dot anchored to the tab corner (owner-approved in round 5), not the picture's straddle |
| docket-a05/older-dark-1198 | 147 | header text anti-aliasing |
| docket-a05/unknown-dark-1198 | 223 | header reads "window unknown" where the mockup showed a revision; anti-aliasing |

- The tip's before equals the approved `before.png` at 0 px.
- All ten retaken files are pixel-identical to the round-5 evidence (0 px, no fuzz), so the numbers above are the same as rounds 4 and 5.

**Not retaken.** The extras outside the manifest are still the round-5 files (tip `550e856a`, head `a8ec4f2a`): `different`, `relaunch-failed`, `newer-nobadge-658` and the two `live-*` shots. The brief asked for the five manifest changes. Relaunch-failed was re-verified at `3be1987c` in round 5 (0 px); the others were not rechecked at this head.

## Gate

Not rerun. The brief asks for a new gate only if a newer tip was merged, and none was. The last gate passed at this same HEAD in round 5:

    check_gate docket-a05: ok
    gates feat/docket-a05-revision-marker: ok

Passing HEAD: `3be1987ca3857cc6035290e125928ec8c37c15f9`. Command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

## Review
No code changed, so there are no new findings. Open items carried from round 5: keyboard access for the dot and the relaunch pill, and the mark refreshing only at startup and activation.

## Commits
None this round.

## Try it
Unchanged from round 5. There is no preview or walkthrough: this is the desktop window, and the brief lists no browser checks.

## Sessions and processes
- No hc terminals or child sessions were started.
- Per the new rule, I stopped only processes I started, by the PID recorded at start: headless sway (2657641), the virtual keyboard (2659650) and each sandbox window. I changed my capture helper to record the window's PID at start instead of finding it by name. All are verified gone.
- The only docket window on Hyprland is the owner's (pid 468628), untouched.
