# docket-sux: Merge and regate

Merged cached `origin/main` at `ebdd0daba673438d93aeee15b92ad090c3724963` into `feat/docket-sux-pr-type` without conflicts. The merge commit is `f4161942f7082ccc5db205d2ed7b0a00db83901f`. No feature edits this round. The checkout is clean; nothing was pushed.

## Evidence

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 f4161942f7082ccc5db205d2ed7b0a00db83901f

Rebuilt both pins and ran the native window in private headless Sway with the same made-up projects, dimensions, themes and crops as round 2. `evidence/manifest.json` points to the new `-r3.png` pairs. All images show only the cards, not the tabs or footer.

| Change | Before vs. round 2 | After vs. round 2 |
| --- | ---: | ---: |
| `docket-sux/mixed-1198-dark` | 0 | 0 |
| `docket-sux/mixed-658-light` | 0 | 0 |
| `docket-sux/personal-1198-dark` | 0 | 0 |
| `docket-sux/personal-658-light` | 0 | 0 |

Counts are from `magick compare -metric AE`.

Visual change: docket-sux/mixed-1198-dark: Production gets its type label only. Prototyping shows build and tests; the protected-path chip wraps.

Visual change: docket-sux/mixed-658-light: The protected-path chip fits beside the branch; the existing repo chip wraps.

Visual change: docket-sux/personal-1198-dark: The Personal cards show two, one, and zero requirements; the second chip on the first card wraps.

Visual change: docket-sux/personal-658-light: The same two, one, and zero requirements in the narrow light view.

### Differences from the approved pictures

None in the card crops. In the uncropped frames, the footer changed as expected. The wide Board's `Building (0)` spinner was captured at a different animation phase; it is outside the cards.

## Review notes

- **Standards:** Reviewed against the brief base and against `ebdd0dab` to isolate the feature diff. Both `git diff --check` runs passed. The pull-card code and tests are identical to `83dacdd9`; no protected paths or ticket records were edited by this build. No open findings. Inherited footer implementation was not re-reviewed.
- **Spec:** No behavior change in this merge round. The new crops match the previously approved card pixels, and the workspace gate includes the typed-verdict render tests. No open findings.
- **Risk:** The merge adds no new feature-side persistence, API, wire format, shared configuration or concurrency changes. The round 2 exact-head analysis still applies. No live GitHub or macOS check was run.

## Try it

Open **Pull requests** in a tracked Personal or Prototyping project and compare a pull still waiting for evidence with one whose evidence is complete. Switch to **All projects** to see the same chips beside the branch. The manifest shows both fixture views without requiring changes to a real pull request. No browser preview, database or walkthrough recording applies to this native window.

## Final gate and handoff

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-sux --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 on `f4161942f7082ccc5db205d2ed7b0a00db83901f` against `ebdd0daba673438d93aeee15b92ad090c3724963`.

```text
check_gate docket-sux: ok
gates feat/docket-sux-pr-type: ok
```

`docket check --json`: valid, zero errors, 24 unrelated warnings. No remaining build work at this pin. No child agents or scratch windows remain. Finished terminals for retirement: `t5s0`, `t5s1`, `t5s3`, `t5s7`.
