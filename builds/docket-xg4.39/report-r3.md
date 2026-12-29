## Summary

Merged cached `origin/main` with the requested title in `6fdec0faa2c67511acc97a439cdcbdccf21ac795`. No conflicts and no product edits. Replaced the six Before/After pairs in [the evidence manifest](evidence/manifest.json) without changing the filenames.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 6fdec0faa2c67511acc97a439cdcbdccf21ac795

Visual change: docket-xg4.39/one-dark-1198: The slashed server replaces the regular icon, and the full machine name fits.
Visual change: docket-xg4.39/one-light-658: The compact tab shows the slashed server and full machine name.
Visual change: docket-xg4.39/several-dark-1198: Ash, Elm, and Fir fit without inline status text.
Visual change: docket-xg4.39/several-light-658: All three compact tabs fit with the Leading marks.
Visual change: docket-xg4.39/tooltip-dark-1198: Hovering the offline tab shows “Unreachable.”
Visual change: docket-xg4.39/tooltip-light-658: Hovering the compact light tab shows the same tooltip.

Used the unchanged `.pi/scratch/capture.py` in private headless Sway: the same made-up machine names, theme values, widths, hover coordinates, and crops. Before ran from a build of the pinned main archive; After ran from the merged worktree. Both `cargo build -p docket-cli --locked --offline` invocations and both captures exited 0 in `t78f`. `cmp` verified all 12 files at their final paths. The picked references were extracted from the exact Git commit in the design URLs and matched the prior downloaded copies byte-for-byte. The tooltip baselines use the corresponding one-machine Before, as in the accepted round.

### Differing pixels

`magick compare -metric AE` found zero differing pixels in every comparison. Main's changes did not change any captured pixel; between the two main pins only gate scripts and tracking documents changed, not the window or its dependencies.

| Change | After vs. accepted After | After vs. picked Leading | Before vs. picked baseline |
| --- | ---: | ---: | ---: |
| `one-dark-1198` | 0 | 0 | 0 |
| `one-light-658` | 0 | 0 | 0 |
| `several-dark-1198` | 0 | 0 | 0 |
| `several-light-658` | 0 | 0 | 0 |
| `tooltip-dark-1198` | 0 | 0 | 0 |
| `tooltip-light-658` | 0 | 0 | 0 |

## Review notes

- **Standards — Ready.** Reviewed the branch delta against the specified base and separated the changes inherited from main. The ticket's five-file delta is unchanged: existing icon registry and tooltip lifecycle, no new state transitions or lint exceptions. `git diff --check` passed; `docket check` found no errors (existing queue warnings).
- **Spec — Ready.** All six After captures match Leading exactly. The merge leaves the accepted implementation, accessible label, reachable branch and reachability logic intact. Accessibility was not rerun in this recapture-only round.
- **Risk — Not triggered by this build.** No changes to persistence, wire formats, public APIs, shared configuration or concurrency in the ticket delta. Main's already-landed gate scheduling is outside the ticket delta.

No remaining build work. The publication gate was intentionally not run; publish owns it. No push, PR, test-agent sessions, or preview. `t78f` exited 0 and all recorded scratch process PIDs exited.

## Try it

Open the six pairs in [the manifest](evidence/manifest.json). In the installed native window, hover an offline machine tab: the slashed server sits before its name, and “Unreachable” appears only on hover. No browser preview, database, walkthrough, or recording applies to this native recapture.
