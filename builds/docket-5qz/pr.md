## Summary

A recommendation, with a trial, on whether tickets should live on their own branch that docket commits to and syncs by itself. The note is `notes/2026-12-25-research-tickets-own-branch.md`; the trial is `scripts/tickets-branch-trial.sh`.

**Recommendation: keep tickets beside the code for now.** Cut the volume and the wait inside today's layout first: `records_merge = true` so a records pull request needs no Approve, and fewer committed build records. If records still wait too long after that, take option B (an orphan `records` branch checked out at `tickets/`, committed and synced by docket), not a separate repository.

```text
A  today: tickets/ in the code branch, carried by records pull requests
B  orphan records branch, checked out at tickets/, docket commits and syncs
C  a separate tickets repository
```

B works in the trial, but it breaks everything that treats `tickets/` as a path in the code repository: the guards, `closeout.py` record paths, build worktrees (they need a link) and `git grep`. Specs stay with the code; briefs, reports and loop logs would move with tickets. Project settings (docket-n0r.9) can share the sync loop but not the store.

Tickets: docket-5qz

## Try it

```
scripts/tickets-branch-trial.sh /tmp/tickets-trial
```

It builds a scratch origin and two checkouts there and touches no real repository. You should see nine steps: a ticket edit in one checkout arriving in the other without a pull request, different sections of one ticket merging, the same line edited on two machines stopping with nothing lost, a code pull request carrying no ticket files, and going back to today's layout with history kept.

## Evidence

- The coordinator reran the trial in a scratch directory; all nine steps reproduced.
- Re-measured in the docket checkout: 650 ticket files, 3,339 build files, 1,448 uncommitted entries (1,424 under `builds/`, 20 under `tickets/`).
- Not verified: what happens to an owner question after a sync conflict, two docket processes syncing at once, offline use, and the real guards against a nested `tickets/` repository. The note marks these.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

A note and a trial script; nothing changes how docket runs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
