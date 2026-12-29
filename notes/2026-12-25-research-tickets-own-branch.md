# Research: should tickets live on their own branch that docket syncs by itself?

Date: 2026-12-25. Ticket: docket-5qz (decision). Agreed in docket-q-491c792d846b3215.
Marks: **[V]** verified today in a file or command named beside it. **[I]** inferred, not checked directly.
Nothing real moved: the trial ran in a scratch repository (`scripts/tickets-branch-trial.sh`).

## Recommendation

**Keep tickets beside the code for now.** Fix the volume and the delay inside today's layout first:
the three sibling tickets from docket-q-491c792d846b3215 (`~` in build records, commit only what you
would reread, stop adding pictures), and turn on `records_merge` so a records pull request needs no
Approve. If records still wait too long after that, take **option B** (an orphan `records` branch
checked out at `tickets/`), not a separate repository.

Why not move now: the trial shows the branch works, but its benefit (no wait, no records-only
commits in code history) is mostly reachable with the cheaper fixes, and it breaks readers that
treat `tickets/` as a path inside the code repository: guards, `closeout.py`, build worktrees. The
measured pain is mostly noise (727 modified build files; 112 of 125 MB of build records are pictures,
from the question text), not where the files live. Today `git ls-files` in this worktree shows
650 ticket files and 3339 build files [V].

## Today's behaviour (what any option must keep working)

- Tickets are plain Markdown at `<checkout>/tickets/<id>.md`. [V] `crates/docket-core/src/repository.rs:228` refuses a checkout without `tickets/`; line 561 writes `tickets/<id>.md`.
- Layout checks refuse documents outside the allowed folders. [V] `crates/docket-core/src/layout.rs` (`DOCUMENT_PATHS` lists `tickets/a.md`, `builds/ex-a/report.md`, `notes/...`).
- Ticket edits stay uncommitted until a pull request carries them. [V] `~/dev/utils/skills/skills/dispatch/closeout.md` step 9: `publish` carries tickets and build documents, `closeout.py records` publishes the rest (`closeout.py:1444`).
- A pull request touching only `tickets/` or `builds/` may merge without owner Approve when `records_merge = true` is in the cached `origin/<default>:docket.toml`. [V] `docs/specs/pull-approval.md:30-37`, `docs/specs/docket.md` (docket-0my).
- Docket already supports a work branch other than the default (`work_branch` in `docket.toml`, or `docket work-branch NAME --owner`) and a linked project whose tickets sit in a separate checkout from the code (`code_repo`). [V] `crates/docket-core/src/config.rs:338-421`, `config/link.rs`, `docs/specs/docket.md:113-126`.
- Guards treat records as paths of a git checkout: `docket-owner.py` `checkout_record` matches a top-level `questions` or `steps` folder of the git top level; `closeout.py:900` treats `builds/`, `tickets/` and `docs/specs/` as record paths. [V] `~/.claude/hooks/docket-owner.py:1122`, `closeout.py:900`.
- The main checkout today has 1448 uncommitted entries: 1424 under `builds/`, 20 under `tickets/`. [V] `git -C ~/dev/utils/docket status --short`.
- Pictures are already untracked: `.gitignore` has `builds/*/evidence/`. [V]

## Options

**A. Keep today's layout** (tickets and builds on the code branches, carried by pull requests).
- Breaks nothing. Costs: records wait for a carrier or a records pull request (108 hours in one case); 759 of 2,273 docket commits in 30 days touched only tickets or builds (both figures from the ticket).
- Improvements already filed or available: `~` paths, commit less, no new pictures, `records_merge = true`.
- Back out: nothing to do.

**B. Orphan `records` branch, checked out as a worktree at `<checkout>/tickets/`; docket commits, fetches, rebases and pushes it itself.**
- Same plain files at the same path in the main checkout, so readers that open `<checkout>/tickets/<id>.md` keep working (trial steps 2-3).
- Breaks:
  1. Code build worktrees do not contain `tickets/`; each needs a link to the main checkout's folder (trial step 7), which `launch.py` would have to create.
  2. `git grep` and `fd` in the code checkout skip `tickets/` because the folder must be excluded from the code repository to keep `git status` clean; `rg` still finds it (trial step 2; `fd` and `git grep` run in the trial's checkout B returned only `code.rs`).
  3. Tickets no longer appear in a code pull request, so a reviewer no longer sees ticket and code together, and `publish` and `records` stop carrying tickets.
  4. Guards and scripts that find records by git top level (`checkout_record`, `closeout.py:900,1444`) must learn that `tickets/` is its own repository. [I] not tried against the real guards.
  5. Docket must run git in two repositories and lock both.
- Two machines, same ticket: different sections merge by rebase; the same line stops with a conflict and keeps the local commit (trial steps 4-5). Different tickets never conflict (step 6). History stays linear.
- Back out: fold the branch into `main` under `tickets/` with its history (trial step 9: `merge -s ours`, then `read-tree --prefix=tickets/`).
- Cost: moderate. A work branch and linked project already exist, so some resolution code is there [V], but every reader above must change together.

**C. A separate tickets repository** (the existing linked project shape).
- Same plain files, kept elsewhere. Breaks everything in B, plus clone locations, a second remote and a second set of credentials.
- Back out: copy the files in and remove the link. Cost: highest. It is worth it only if tickets must outlive or be private from the code repository; nothing in this ticket says so.

## The six questions

1. **Same ticket edited on two machines or work trees.** Today a clash surfaces when two branches meet in a pull request, days later. Under B each write is committed and synced, so a clash shows within one sync: different sections merge, the same line stops and keeps the local commit (trial steps 4-5). Docket must turn that stop into one question for the owner; the trial shows the stop, not the question. Two work trees on one machine share one folder, as today.
2. **Plain files for agents and search.** A and B give the same file path in the main checkout. B needs a link in each code work tree, and the exclusion hides `tickets/` from `git grep` and `fd` (not `rg`). Build sessions already run `docket` from the main checkout (`brief.md`, This build), so CLI use is unaffected; bare file reads are what a link must carry.
3. **Specs, briefs, reports.** Split by who reads them. Specs (`docs/specs/`) stay with the code: they are reviewed with the change and tickets name them (`closeout.md` step 9). Briefs, reports and loop logs (`builds/<ticket>/`) are records and move with tickets under B; they are 1424 of the 1448 uncommitted entries. Pictures stay ignored. Notes and `docs/` stay with the code.
4. **Project settings (docket-n0r.9).** Same mechanics, not the same store. Settings are per user and cross-project, and n0r.9 already chose a small private repository. The loop in the trial (commit, fetch, rebase, push, stop on conflict, ask) is what n0r.9 needs, so the code can be shared; the data and remote should not be. Do not hold n0r.9 for this decision.
5. **Does it replace records pull requests and `records_merge`?** B replaces the records pull request for tickets and builds and makes `records_merge` moot for them. It does not replace pull requests for code or specs. Under A, `records_merge` already removes the Approve wait; what remains is carrying the pull request.
6. **Is keeping the layout better?** A fair case for A: tickets stay reviewable beside the code, no new repository or lock, every reader works unchanged, and the biggest measured costs (the `~` mismatch behind most of the 727 modified build files, pictures) are fixed without moving anything. The case for B: records stop riding code carriers, a ticket write reaches other machines in seconds, and 759 of 2,273 records-only commits leave the code history. B costs the readers listed under option B. With those readers all owned here, B is feasible but not yet worth its change set.

## Decision for the owner

| | Latency of a ticket edit | Code history noise | Readers to change | Back out |
| --- | --- | --- | --- | --- |
| A + fixes | until a records pull request merges (no Approve wait with `records_merge`) | stays, shrinks with the filed fixes | none | none |
| B | seconds | gone | guards, `closeout.py`, `launch.py`, docket (two repos) | one merge commit |
| C | seconds | gone | all of B plus clones and remotes | copy files back |

Pick A with the filed fixes plus `records_merge = true`; reopen B if records still wait too long. If you want B now, the first slice is a docket write path that commits and syncs `tickets/` as a worktree, and guards taught that the folder is its own repository.

## Trial

Rerun: `scripts/tickets-branch-trial.sh [scratch-dir]` (default: a `mktemp -d` under `$TMPDIR`). It builds a bare origin, two clones (A, B) each with `tickets/` as a worktree of an orphan `records` branch, a build worktree and a code branch, and touches no real repository. Output of the run on 2026-12-25:

```
== 1. Set up: origin with code on main, tickets on an orphan branch 'records' (its root is the tickets folder)

== 2. Two machines. Each has the code checkout on main and tickets/ as a worktree of 'records'
A code branch: main   A tickets branch: records
rg default (respects the exclude that hides tickets/ from git status): 2 files found
rg --no-ignore: 2 files found

== 3. Edit a ticket on A; it reaches B with no pull request
code tree dirty on A? 0 files (tickets are not in the code branch)
synced a25415a
B sees: status: in_progress

== 4. Two machines edit DIFFERENT sections of the SAME ticket: merges
synced e1cc3cd
synced c1aa9de
A final t-1:
  ---
  id: t-1
  status: in_progress
  ---
  ## For you
  Ship it today.
  
  ## Notes
  - A note from A
linear history: 4 commits, merges: 0

== 5. Two machines edit the SAME line of the SAME ticket: sync refuses, nothing is lost
synced eeb3025
SYNC CONFLICT in: t-1.md 
B keeps its commit locally: tickets: t-1 reopened (B)
a question for the owner would be raised here; B is ahead by 1 commit(s)

== 6. Different tickets edited at once never conflict
synced 64ca480
synced a3381e4

== 7. A build worktree for code sees tickets by one symlink to the main checkout's tickets/
build tree reads: 7 lines from tickets/t-2.md; code status clean: 0 changes

== 8. A code pull request carries no ticket changes
files in the PR: code.rs 

== 9. Going back: put tickets/ into main again with history kept
Automatic merge went well; stopped before committing as requested
main now has: tickets/t-1.md tickets/t-2.md 
history reachable: 7 records commits are ancestors of main: yes
```

Not covered by the trial [I]: the owner question after a conflict, lock contention between two docket processes, offline behaviour (a failed push leaves the commit local and the next sync retries), and the real guards with a nested repository.
