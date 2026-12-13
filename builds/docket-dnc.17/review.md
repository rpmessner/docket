# Review: docket-dnc.17 round 1 (coordinator)

One Important finding, about integration.

1. **`docket ui` is missing from the catalog, and main has moved.** The window merged to main (PR #19) and added `mod ui;` and the `ui` verb to `crates/docket-cli/src/main.rs`. Merging origin/main into this branch conflicts across the argument handling you replaced. You own the new parser, so you do this merge: run `git fetch origin` and `git merge origin/main` in your worktree (this one merge is authorized; commit it with a message starting `chore: merge main`), resolve main.rs in favour of your catalog-driven parser, and add `ui` to the catalog with help text, an example and its place in the window group. `docket ui` must still open the window and `docket ui --help` must print help without opening one. The walking test must cover it.

Then rerun the gate and the existing CLI tests, write report-r2.md beside the first report (short: what changed, the full `docket help` text, gate result, SHAs) and send me its path.
