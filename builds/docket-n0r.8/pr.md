## Summary

Projects can run their own steps before the pull request and after the merge, set from project settings, and each ticket shows their results. An Install with no command can be replaced with a step.

Tickets: docket-n0r.8
Design: docket-n0r.8 docket-q-79b0f44f203d7cd1 7805e5dcd81ad532e415addbc079e1e732de059e6f88b356fd24bc96ee3cd7b3 A: build as drawn, but say 'No install command'
Visual change: docket-n0r.8/no-steps-1600: settings show the custom steps sections with no steps yet
Visual change: docket-n0r.8/add-step-1600: the add-a-step form in settings
Visual change: docket-n0r.8/invalid-field-1600: an invalid field keeps its text and shows the error beside it
Visual change: docket-n0r.8/step-results-1600: the ticket drawer shows step results, newest first
Visual change: docket-n0r.8/install-words-1600: Install with no command says No install command, with Replace with a step

- **Settings:** Add, edit, remove, or reset custom steps before the pull request and after the merge. Invalid fields keep the typed text. The form only edits the draft; Preview and save still writes the version.
- **Install:** An undeclared Install says **No install command**, without timing controls. **Replace with a step** is separate from **Add another step**. After Save, the existing Install choices control the replacement. The rule copy carries it once as `install_step`, separate from `custom_steps`.
- **Ticket:** The drawer reads recorded results newest first, labels earlier attempts, and shows a duration only if recorded. It reads the separate Install receipt without changing the ticket's status or adding a stage.

## Try it

Desktop only: no preview unit, URL, database, browser walkthrough, or recording. Open the candidate with `/var/tmp/docket-n0r.8-custom-steps/target/debug/docket ui` and choose a registered scratch project:

1. Open **Projects → gear → Before the pull request → Add a step**. Name it **Build samples**, enter `printf 'samples built\n'`, and try a `0`-second limit. Expect the limit error and both typed fields to stay. Change the limit to `30`, then **Add to draft → Preview and save → Save**.
2. Start a fresh scratch ticket. At publish, expect **Passed** on the ticket. Edit the step to `exit 4`, save, and start another scratch ticket. Expect **Failed**, exit code 4, and no opened pull request. The separate send-back and owner-notice checks need the updated Skills runner.
3. On a scratch project with no declared Install command, open **After the merge → Custom steps → Replace with a step**. Stage `printf 'installed\n'`. Install must still say **No install command**. Save, then reopen Install to see **Always / Only for risky changes / Never**. The updated runner is needed to try executing this replacement.

## Evidence

Captured: d25465185f52fc12290bf797e4a39fc583af0895 401be7d0a3fa9fad44a3aa29bfcd0cd747abd292

65 focused core tests and 33 focused window tests passed on the final head. Focused strict Clippy passed. The failing-first checks covered draft creation, invalid fields, previewing a rename, older and timed receipts, and saving and reading the separate Install replacement. After the merge round, removing the only unsaved step exposed a nested store lock; the regression test now passes with the discard applied inside the existing lock. Logs: `/var/tmp/docket-n0r.8-custom-steps/` (`*-red.log`, `core-final.log`, `window-final.log`, `clippy-final3.log`).

All five 1600px light pairs use made-up data captured in private Sway. PNGs and `manifest.json` are in `~/dev/utils/docket/builds/docket-n0r.8/evidence/`.


An extra headless frame confirmed the separate **Replace with a step** and **Add another step** buttons. OCR missed those two labels in the extra frame; I checked them visually and the window test clicked the replacement. For composition, the inline error stays next to its own field (law of proximity). For affordance, the draft action is visibly disabled while the field shows the reason; Save remains separate.

Each capture matches the picked A picture except: the Install summary beside the custom steps uses the newly picked No install command; `invalid-field-1600` also shows the existing local-save message from the real fixture; `step-results-1600` lacks the mock's Example data label, and the results card sits 103px lower because #632's Ticket rules card now comes first in the drawer, on main too.

Still needs skills to run live: retry history and timing (sk-04s.16), running an Install replacement once under the Install policy (sk-04s.17), and sending back a failed pre-PR step (sk-04s.18). docket reads those receipts as soon as skills writes them.

## Merge Danger

**Door:** two-way

**Blast Radius:** settings

Adds optional settings and receipt fields; current docket reads old records. Older docket binaries that reject unknown settings fields must update before anyone saves an Install replacement.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
