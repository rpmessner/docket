## Summary

Tickets: docket-f92
Design: docket-f92 docket-q-3b069295edafbb2d 38ed2d7e026da8bee794b78c9598281bca4bf483894655ff2ffac97c0543ade7 Grouped
Visual change: docket-f92/list-dark-658: in a linked repo, recorded pull requests and stacks come first and "Managed on GitHub" lists the rest below a rule; 658 dark.
Visual change: docket-f92/list-light-1198: the same at 1198 light, with #15 stacked above #14 and "Waiting for the one below it."
Visual change: docket-f92/record-light-658: opening an unrecorded pull request shows "Record in Docket"; 658 light.
Visual change: docket-f92/record-dark-1198: the same at 1198 dark.

D3 of the linked code repo split. In a linked repo only pull requests Docket knows about can be approved (owner decisions docket-q-3b069295edafbb2d and docket-q-235a457a4d8ec193).

```text
a pull request in a linked repo is from Docket when
  its head branch is <kind>/<prefix>-<ticket>-<slug> and names an existing ticket
  or its URL is a line in recorded-pulls.txt (committed in the ticket folder)
approval (window, recheck, docket pull show, merge guard) also needs
  base == work branch
stacked: target is a recorded pull's branch → shown above its parent, "Waiting for the one below it.", no Approve
unrecorded: below "Managed on GitHub · N", no buttons
  open it → "Record in Docket" (window only, as the owner) → one committed line → approvable
unlinked repos: unchanged
```

`docket pull show <url> --json` now returns `approved: false, reason: "unrecorded"` for an unrecorded pull request in a linked repo.

## Evidence

Captured: 06fdb36c5fd588b92ca3099d0283ae0123025466 9d79701c829c4540b2b33dd88ef2ddab69e2e31b

Made-up data: project alpha linked to ./darkroom (silverleaf/darkroom, work branch develop); #9 unrecorded, #14 recorded, #15 recorded and stacked on #14. 658 and 1198, dark and light.

- `verify-merge.py` against the dotfiles hooks and the pi guard: 17 receipt cases across Python, shell and Pi, 0 discrepancies, including new linked-unrecorded, linked-recorded and linked-stacked cases. Its unit tests pass.
- Core receipt tests (15), recorded-file parsing that refuses symlinks and malformed lines, and record_pull's commit and rollback.
- Window: the pull decision machine gains Unrecorded and Stacked states that refuse Approve, Send back and Retry; window tests for grouping, stacking, Record in Docket, and All projects.
- Full gate recorded with closeout at the head.

**Not verified:** a macOS test run, and a live linked GitHub repo; both wait for a Mac check.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

The merge guard reads `docket pull show`; in linked repos it now refuses unrecorded or off-target pull requests. Unlinked repos are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
