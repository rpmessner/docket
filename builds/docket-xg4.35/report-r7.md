# Fitted pull request cards: recapture on main

Captured: 679b574191c8939b34a607dca786712578865c73 f07b6619b3e86b00d17314a12d3fe8d12168e140

Merged `origin/main` with the requested title, `chore(docket-xg4.35): merge main into feat/docket-xg4.35-pr-card-fitted`. The only conflict was an add/add on `tickets/docket-xg4.35.md`. At the coordinator’s direction I kept main’s copy, which replaces the old `stage: "build"` with `stage: "review"` and includes three newer notes. The merged ticket matches main byte for byte. No feature edits.

## Evidence

Rebuilt both revisions and used the accepted capture scripts in private headless Sway with the same fixture data, view sizes, themes, pointer positions, and crops. Replaced all seven PNGs and rewrote the [manifest](evidence/manifest.json) without changing any keys or filenames. All files named by the manifest match the fresh captures.

Visual change: docket-xg4.35/personal-1198-dark: Waiting and sent-back cards each lose the 29 px band. Copy number sits in the header; the Personal label and chips stay put.

Visual change: docket-xg4.35/personal-658-light: Both cards lose the same 29 px band. The review chip still wraps below the gate chip.

Visual change: docket-xg4.35/minimum-pane: The copy icon sits just left of Pictures without shifting its right inset.

Visual change: docket-xg4.35/copy-tooltip: Hover shows Copy number without changing card height. After only.

## Differences from the accepted pictures

`magick compare -metric AE` counts differing pixels. The new After crops match both the accepted round-six files and the owner’s published pick. The new Before crops also match the prior Before files. No pixels changed, including from main’s changes.

| Change key | After vs. accepted r6 | After vs. owner pick | Before vs. accepted r6 |
| --- | ---: | ---: | ---: |
| `personal-1198-dark` | 0 | 0 | 0 |
| `personal-658-light` | 0 | 0 | 0 |
| `minimum-pane` | 0 | 0 | 0 |
| `copy-tooltip` | 0 | 0 | — |

## Review notes

- **Standards:** The ticket diff against merged main passes `git diff --check HEAD^2...HEAD`. The brief-base check flags Markdown line breaks in unrelated integration reports. The Fitted renderer, Copy number component, and tests are unchanged from the accepted head. No open ticket findings.
- **Spec:** The crop script measured 29 px less height on both waiting and sent-back cards in both widths. The minimum-width icon and tooltip match the pick exactly. Keyboard activation, live forge, and macOS were not retested in this recapture.
- **Risk:** No ticket-side persistence, wire format, public API, shared config, or concurrency changes. Review was limited to the accepted ticket and what main’s merge changes in these crops.

## Try it

After the coordinator relaunches the native build, open **Pull requests** and narrow the pane. Hover a ticket-linked card with Pictures or tab to Copy number. At minimum width the icon appears just left of Pictures; Enter or Space copies the ticket number. No browser preview, database, seed, walkthrough, or recording applies. All private capture processes exited; terminal `t79g` exited 0.

## Final gate

Not run as directed; publish runs it. Both capture builds and the capture command exited 0. `docket check` reported valid with zero errors and existing warnings. The worktree is clean. No push, PR, or install by the build.
