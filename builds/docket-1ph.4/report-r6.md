# docket-1ph.4 — Recapture after merging main

Captured: 679b574191c8939b34a607dca786712578865c73 e11b597d77cfc7ae5a4e16eee76a46ddd7c45d8a

Merged `origin/main` with the required title `chore(docket-1ph.4): merge main into feat/docket-1ph.4-phone-inbox`. At t5cg’s direction, took main’s side of the sole conflict, `tickets/docket-1ph.4.md`. Compared with the previous branch copy, the resolution only adds main’s December 21–22 instruction notes. No manual product edits; the worktree is clean.

## Evidence

Built the locked CLI from both pinned commits. Before’s `docket help inbox` exited 2 (`unknown command 'inbox'`), so all seven Before cells remain `new`. At the merged head, the unchanged `.pi/capture-inbox.py` rendered the same fictional records in private headless Foot/Sway: 40×36 dark and 60×36 light, same crops and four-panel shared-states layout. Capture terminal `t79d` exited 0; its Foot and Sway processes are gone. No owner window was used.

Updated `evidence/manifest.json` to point to the seven new `evidence/<key>/after.png` files, keeping the change keys, order, and image filenames. All installed files match the new captures byte for byte. The previously accepted images remain in `.pi/design/docket-1ph.4/` for comparison.

## Pixel differences from accepted After images

`magick compare -metric AE OLD NEW null:` exited 0 for every row:

| Change | Different pixels | Due to main |
| --- | ---: | --- |
| queue | 0 | None |
| queue-wide | 0 | None |
| partial | 0 | None |
| pr-detail | 0 | None |
| owner-refusal | 0 | None |
| desktop-handoff | 0 | None |
| shared-states | 0 | None |

The four shared-state source images also each returned AE 0. There are no changed pixels to explain and no departure from the accepted implementation captures.

## Review notes

- **Standards:** The original feature diff against `ee9052dd` was reviewed in round 2. This round’s merge resolution only takes the ticket notes; inbox code, terminal adapter, and capture fixture did not change from the prior head. `git diff --check origin/main HEAD` passed. The first-parent check spotted a trailing Markdown line-break space in `builds/docket-p9m.19.15/report.md:29`, confirmed present on main and left alone. `docket check --json` returned valid, zero errors, 31 warnings. No round-specific product findings.
- **Spec and UX:** The captured queue still separates groups and marks the selected row; detail keeps `Esc Back` visible and offers no write control. All seven captures are pixel-identical to the accepted After images. Esc retention and handset controls were not retested in this recapture round.
- **Risk:** Main changed the shared forge pull listing and optional collision fields. The captured normal and partial paths still render the PR row, full PR detail, or the intended unavailable warning with the same fixture. This does not test the live forge. No new risk introduced by the ticket resolution.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40`. It seeds temporary records and a fake forge, not a database. Down then Enter opens the pictured question full-screen; Esc should return to its highlighted row. No browser preview, walkthrough, or recording applies.

No full gate run, push, or PR. Publication owns the gate and the PR body’s capture pin; `pr.md` was not edited in this round.
