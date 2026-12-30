# Skipped: fm-0v5.13 is closed

The ticket says to skip the pause conversion if `fm-0v5.13` is already closed. In the foreman checkout, `docket show fm-0v5.13` reports it closed on December 27 without starting. Its close reason names `fm-2hj` as the replacement, and `docket show fm-2hj` reports that work is in progress.

I did not request owner action, set any pauses, remove any blockers, or retarget the pauses to the replacement. The build branch is unchanged. No commit, Rust checks, or contract changes were needed. `docket check` in the worktree reported no errors, with unrelated Go and claim warnings.

If the code moves still need to wait for the replacement, confirm the new release condition with the owner before changing any records.
