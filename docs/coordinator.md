# Coordinating docket

For the coordinator session of this repo. It records what cannot be read from the code. The house
`dispatch`, `pr` and `tickets` skills still apply; this file adds what is specific to docket.

## Branches and folders

- `main` is protected. Nobody pushes it.
- Read `docket branch --json` in the main checkout before dispatch or publication. Branch builds
  from `work_branch` and target it with their pull requests. Work normally lands on `main`.
- Use a separate work branch only for an epic that must land all at once. Record its name (including
  the epic ID), `work_branch_epic` and `work_branch_until` in `docket.toml` on `main`. The end is
  `epic-close` or a `YYYY-MM-DD` date (UTC). A blocker counts as done once it lands on the work branch.
- While an epic branch is active, keep one worktree on it, beside the main checkout, for merging and
  installing. Build worktrees are siblings named after the build.
- Declare release branches in `release_branches`, separate from the work branch. Never agent-merge
  into one; `release_branch` in `docket pull show --json` is a refusal, not approval.
- Captures for pull request bodies live on the `pr-assets` branch, in its own worktree. Never put a
  capture of the owner's real window there: the repo is public.
- The main checkout stays on `main`. Tickets are created there. Briefs, reports and evidence are written
  there under `builds/<ticket>/` and copied into the build's branch at close-out.
- The restart record for every build (terminal, worktree, branch, base, model, rounds) is one
  append-only file: `builds/docket-dnc.11/loop.md` in the main checkout.

## At every wake

Run `docket check` in the main checkout. For uncommitted ticket warnings, compare the named files
with the work branch. Publish outstanding edits in a small records pull request into that branch.
Never commit to `main`.

If an epic branch is 3 days behind, bring `main` into it. If the epic closes or its end date arrives,
open the pull request into `main` that day. Remove `work_branch`, `work_branch_epic` and
`work_branch_until` in that pull request. The warning stays until the merge reaches cached `origin/main`.
If the branch has no epic or end condition, fix the record before it drifts.

## Launching a build

1. The ticket has the owner's Go and `docket ready` lists it, or its only open blocker is already on
   the integration branch.
2. From the main checkout, `python3 ~/dev/utils/skills/skills/dispatch/scripts/launch.py prepare <id> --name <build> --branch <branch>`.
   It creates the sibling worktree from the integration branch (`docket branch`) and records the base commit
   in the build's `loop.md`. Do not run `git worktree add` by hand.
3. Copy the ticket file into the worktree **from the integration branch's version if it exists there**;
   only a ticket created since then is copied from the main checkout. A main checkout copy can carry a
   legacy `go:` line that fails the round-trip test.
4. Write the fills file (dispatch's `launch.md`, Fills file), then run `launch.py fill <id> --from <fills file>`;
   launch.py writes the brief at the path `docket doc path brief <id> --next` returns. Start from the newest
   brief under `builds/`: its Standing rules block carries the rules that have bitten.
5. Before writing "What exists" in a brief, read the code at the base commit. Tickets written days
   earlier describe an older window; two briefs on 2026-12-14 asked for work that had already shipped.
6. Run `launch.py start <id>`. It starts the build in its own Herdr space and logs the stage and terminal in
   the loop record. Confirm the terminal reached working. Never launch a build with a bare `hc run`.
   `launch.py go <id> --name <build> --branch <branch> --from <fills file>` does steps 2, 4 and 6 in one call;
   use it only when step 3 needs no copy.

Launch everything that is ready, one `launch.py` command after another from the main checkout (dispatch's
`launch.md`, Launch a build). Parallel builds that touch the same view are expected;
conflicts are fixed at integration, not avoided by running one at a time.

## Closing out a build

1. Read the report. Merge the integration branch into the build branch if it moved.
2. Run `bash scripts/gate.sh` yourself and read the result.
3. Check no protected file changed: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`,
   `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. A change there needs the owner's approval.
4. Open the captures and look at them. Text clipped, a second filled button in one row, or a state that
   reads like another one goes back to the build.
5. Spec decision numbers: parallel builds pick numbers blind. Renumber at integration so they are unique
   and in order.
6. Copy the brief, reports and evidence into `builds/<ticket>/` on the build branch. Commit the captures
   to `pr-assets` and link them by commit, so the links survive.
7. If the owner needs to try the installed change, keep the ticket open through review and installation.
   Otherwise run `docket close <id> --reason "<evidence>"` on the build branch. Commit, push the branch
   by name and open the pull request into the integration branch with the `pr` skill's body.
8. For closed tickets, bring the closed ticket and any child files parked by the close back to the main checkout,
   then run `docket check --clean-closed <id>` in the main checkout before ending the build's
   terminal. This clears the shared Go mark kept by the linked close. It is safe to repeat and
   refuses a linked checkout or a missing or non-closed ticket. Do not pass `--owner`.
   For legacy tickets without Go, review `check`, run `docket park-unmarked` in that repo's
   main checkout, then verify `docket ready --unmarked --json` returns `[]`.
9. After each close, check the parent in the main checkout. If no open descendants remain,
   propose closing the epic to the owner **in the same turn**, or file the remaining work.
   Backlog counts as work. Never close the epic on your own judgment. At epic close, update
   the README or explain in the close reason why nothing changed for readers.

## After the owner approves a pull request

The owner approves on the window's Pull requests tab. That arrives as a notice naming a question;
`docket question show <id> --json` must show an answered confirm with `answer: "accept"` and the
exact URL in evidence. Compare the **last** history entry's `head` to `headRefOid` from
`gh pr view <url> --json headRefOid,state`. Require OPEN and an exact full commit match. A missing
head, a failed lookup or any change (even merging the base cleanly) stops the merge. After an update,
wait for a fresh Approve on the tab. Never ask for approval or file a question about a pull request.

1. In the integration worktree: fetch; confirm it matches the remote integration branch and is an
   ancestor of the pull request's head.
2. Merge with `gh pr merge <url> --merge --match-head-commit <approved-sha>`, alone, with literal
   values. If the branch moves between lookup and merge, stop. Never retry with a substituted SHA.
3. Fetch, fast-forward the integration worktree, confirm it equals the remote.
4. In the clean integration worktree, save the verified commit with `sha=$(git rev-parse HEAD)`.
   Install with `DOCKET_SOURCE_SHA="$sha" python3 scripts/install.py`.
   Stop if the install fails, HEAD moves or the worktree becomes dirty. Before the first receipt
   carrying consumer contract version 1, follow the [consumer rollout](../README.md#consumer-contract).
5. Relaunch the owner's window so it runs the new build: end the running `docket ui` on his docket
   workspace if open and start it there, silently, from his home folder. Confirm the new PID and
   `source_sha` with `docket ui state`. Only after success, use the installed CLI in the same shell
   as step 4: `docket install-receipt publish "$sha"`. It checks the CLI and live window again.
   `docket install-receipt --json` reads the last verified generation even with the window closed.
   This is the only time the coordinator touches his window. Never drive, capture or close it for a test.
6. Remove the build's terminal and worktree.
7. Launch whatever the merge unblocked.
8. Tell any other repo's coordinator that was waiting on the change, with the exact command or output
   shape it needs.
9. For a ticket left open for a trial, finish in the main checkout with
   `docket hold <id> --waits-on owner --reason 'Open Filters and choose Saved. You should see your last search.'`
   Replace the example with what to do and what to expect. Never use a bare hold or status note.
   For a command to copy, use `docket step create --copy` with no hold.
   If a question or step is open on the ticket, it already accounts for the wait. To record why,
   use `--waits-on <question-id|step-id>` instead of `owner`. Pickup shows `hold.ask_text`;
   answering, completing or withdrawing the ask ends the hold on refresh.
   Check `docket hold --list --json` for `other_open_ask`. Verify the named ask covers the
   work before releasing a duplicate with `docket release <ticket-id>`.
   Check `docket ready --go --json` for `waiting_on_you` and the instruction. Read the step outcome
   before closing: verify success or follow up on the owner's reason.

## Guards that refuse commands

Safety hooks check shell commands. When one refuses, do what its message says or ask the owner. Never
rephrase a command to get past it.

- Push one named branch per command: `git push origin <branch>:<branch>`.
- `gh pr merge` runs alone, not chained with anything, and other commands should not quote its text.
- No shell script that writes a file to a path the hook cannot read: use the file tool.
- Stage a conflict resolution in one command and commit in the next, with a plain `git commit`.
- Owner actions (`--owner`, setting Go, answering) are refused outside a scratch repo. Agents do not
  answer questions, set Go, change build limits or edit the owner's docket config.

## Not going quiet

Every ticket with Go is either building, in an open pull request, or has a recorded hold, question or
owner step that says what it waits on. If none is true it is stalled: launch it, or record why not,
before ending a turn. A decision waited on is filed with `docket question new`; something only the
owner can do is `docket step create` (or the trial hold above). A re-scope hold older than an hour
is stalled. Run `docket stalled` before stopping. Chat is not a record.

New tickets are named to the owner in the same message that files them: id, repo, and whether it needs
his Go.
