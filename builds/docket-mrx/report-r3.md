## Recapture

Captured: 679b574191c8939b34a607dca786712578865c73 ebddbda47492ab15fe505a221eebeb67cf171fcb

Merged the cached `origin/main` without conflicts using the requested title. No source edits or push. Rebuilt both revisions and used the same `.pi/mrx-evidence.py` fixture, made-up Atlas data, fake launcher, private headless Sway, widths, palettes, and footer crops. Replaced the manifest and all 13 listed PNGs in `builds/docket-mrx/evidence/`, keeping every filename and change key.

## Pixel comparison

`magick compare -metric AE <accepted> <recaptured> null:` exited 0 for each pair. There are no differing pixels in any crop; main changed none of the pictured footer states. The five new After images still show the accepted Direct layout: repo first, a named initiative action where applicable, and no initiative action or placeholder on the standalone ticket.

| Change | Before AE | After AE | Extra AE |
| --- | ---: | ---: | --- |
| `docket-mrx/both-live-1198-dark` | 0 | 0 | Repo focus pending: 0; initiative focus pending: 0 |
| `docket-mrx/both-absent-1198-dark` | 0 | 0 | — |
| `docket-mrx/repo-absent-658-light` | 0 | 0 | — |
| `docket-mrx/initiative-absent-658-light` | 0 | 0 | Long title: 0 |
| `docket-mrx/repo-only-658-light` | 0 | 0 | — |

## Review notes

- Standards: `git range-diff` matched both accepted patches unchanged; `git diff --check` passed against current main. `docket check` returned valid with no errors.
- Spec: all five pairs and three extras were recaptured. At 658 px the stalled chip remains separate from Start, and the short Atlas title fits on one row.
- Risk: native fixture clicks recorded distinct `--pair --focus --expect t4` and `--scope atlas-01 --focus --expect t3` calls. Real Herdr focus was not tested. No scratch compositor or window remains. Build/capture terminals `t792`, `t796`, `t797`, and `t79c` exited 0; no test-agent sessions were started.
- Full gate not run this round, as requested; publish owns it. Nothing remains for recapture.

## Try it

No preview unit, database, browser walkthrough, or video for this native recapture. From this worktree, `python3 .pi/mrx-evidence.py after .pi/r3/docket-head` seeds the disposable Atlas fixture and writes the five new After frames under `.pi/native/` without touching the owner's window.
