# docket-46v build report

`f07cbf01` on `docs/docket-46v-coordinator-guide` replaces the old workflow with Docket-only guidance: epic work and release branches, public `pr-assets`, Mac pictures, and safe owner-window relaunch and receipt publication. `AGENTS.md` now says when to use a state machine. No code changed.

To review, read `docs/coordinator.md` next to `skills/dispatch/SKILL.md` at skills `origin/main` (`c3da8449`). The saved patch matches the still-uncommitted main-checkout edit by patch ID. The build kept its write-lock wait and silent Hyprland relaunch; it did not change the main-checkout edit.

`docket check` passed with warnings on other tickets. `git diff --check` and the committed diff check passed. Checked both links, the two shell blocks with `bash -n`, and the documented commands through help and read-only probes. `install-receipt` reports its usage rather than a help page. No install, receipt publication, window relaunch, or full gate was run for this docs-only build.
