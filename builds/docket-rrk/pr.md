## Summary

Ticket edits made in the window (Backlog, Bring back, Still wanted, Close stale) rewrite files in the main checkout and nothing commits them. `docket check` now says so when one has sat for more than a day, and the coordinator routine says what to do about it (owner decision docket-q-2b2fe57af7d787e2).

```text
docket check
  for each ticket file in the main checkout's tickets/ (also when run from a linked worktree)
    changed or new compared with HEAD, and last modified more than 24 hours ago
      -> warning: ticket <id> has been uncommitted for <N> hours; publish it in a records pull request
    fresh edit, clean file, or a change only in a linked worktree
      -> nothing
  valid stays true; exit status unchanged
```

`docs/coordinator.md`: at every wake the coordinator runs `docket check` and publishes such edits in a small records pull request into the integration branch, never on `main`. Spec decision 47.

## Try it

```sh
nice -n 19 cargo test -p docket-cli --no-default-features --locked --test documents check_warns_only
```

One passing test; its scratch repo's JSON includes `ticket test-1 has been uncommitted for 25 hours; publish it in a records pull request`. Command line only, nothing to see in the window.

## Evidence

- **Before:** the new test failed with `warnings: []`.
  **After:** old edits (staged and unstaged) and old untracked tickets warn; fresh edits, clean files, linked-worktree-only changes and permission-only commits do not.
- `docket check` on this repo (115 tickets): 107.9 ms before, 117.3 ms after, median of 11 runs.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Adds warnings only. `docket check` runs in commit hooks in several repos: it gets about 10 ms slower and may print one more warning line per stale ticket; it never fails because of them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
