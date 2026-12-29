# Draft: how to fit a long epic title in the footer

**Decision needed.** Main now gives the repo and the epic separate, named coordinator buttons. It wraps the footer at 658 px when a long epic title leaves no room for Check-ins and Limit. The earlier Condense pick calls for one row. Both options keep the two coordinator actions and their wide labels.

- **A — One row, shorten only the epic title (recommended).** The epic button still reads `Focus … coordinator`. The verb, suffix, and button stay visible; the full title is in the tooltip and accessible name. The Check-ins icon, `1 running`, and Limit fit alongside the stalled chip. This preserves the one-row layout. The trade-off is that you need the tooltip to read the rest of a long title.
- **B — Keep two-row wrap for long titles.** If the button with the full title will not fit alongside capacity, keep the main layout: coordinator buttons and the stalled chip above Check-ins, running status, and Limit. You can read the title without hovering, at the cost of another row.

## Pictures

Folder: `.pi/design/docket-xg4.42/` in the build worktree. Each row lists the files in display order.

| Change key | Before (main) | A | B |
| --- | --- | --- | --- |
| `epic-long-658-light` | `before.png` | `ellipsize.png` | `wrap.png` |
| `epic-long-1198-dark` | `before.png` | `ellipsize.png` | `wrap.png` |

## Evidence

The Before binary is from `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`. The two prototype binaries are from a scratch copy of that same main tip. I used private headless Sway with a fictional Atlas repo, a fixture Herdr snapshot, and a launcher contract written only to the fixture's temporary config. The launcher path resolves to the fixture's own stub `coordinator-start`. All captures are footer-only and the capture script checked source ID, size, repo, and epic before cropping.

`magick compare -metric AE` returned 0 for both 1198 px crops against main. It also returned 0 for B versus main at 658 px. At 658 px, A is a 46 px crop and B is an 88 px crop; a same-size pixel comparison would obscure the layout difference. Visual inspection of A confirmed that only the title is shortened: both action borders, the verb and suffix, the stalled chip, Check-ins and Limit are fully visible. The fixture processes exited. `docket check` reported valid, no errors and nine warnings.

## Review notes

- **Standards:** The prototypes live under ignored `.pi/r4/` files. Merge commit `ab82a1618981d6a7af21bc52db3e1ffe54ec68b1` keeps main’s `docket-mrx` layout. `git diff --exit-code 7a422b75 HEAD -- crates scripts Cargo.toml Cargo.lock` confirmed there is no source or build-script diff against main. The worktree is clean.
- **Spec:** The pictures show both options, not an approved implementation. The full-width sweep and interactive accessibility checks are not part of this prototype. No final gate was run.
- **Next:** Wait for the owner’s pick on `docket-q-3fa1059f38997d80`, then implement and verify the selected option. No option code was committed, and nothing was pushed.
