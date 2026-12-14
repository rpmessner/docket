# Brief: docket-pbu — Notices only when a coordinator has something to do

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-quiet on fix/docket-pbu-quiet-notices. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-pbu question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-pbu/report.md, not inside this worktree. Then run `hc send t1 "[docket-pbu report] /home/rpmessner/dev/utils/docket/builds/docket-pbu/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 8a98a5fe6e1fcd6ec9d9ab802d582851862de54d (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
A coordinator stops receiving notices it can do nothing with. Two coordinators report the same noise daily. Read `docket show docket-pbu` (ticket file is in this worktree, uncommitted: commit it first).

## Evidence, all from 2026-12-13
- '[docket] dotfiles #44 merged' reached the coordinator minutes after that coordinator itself ran `gh pr merge` on the owner's approval. Every merge today did this.
- '[docket] ready: <id>' arrived for tickets the coordinator had already launched a build for (the ticket was created, a build started within a minute, then the notice came), for a ticket that had just been closed on a branch and whose file changed during the main checkout's fast-forward, and twice for the same ticket.
- A ready notice is useful in exactly one case: the owner set a Go mark, or a dependency closed, and the ticket is now ready, approved, and nobody is building or holding it.

## Read first
AGENTS.md; docs/specs/docket.md decisions on wake-ups and receipts (22b, 22c, 33, 33a); wake.rs, the receipt table and how the window detects newly ready ids between refreshes; pickup classification (building, held, waiting_on_you, unclaimed); the merged and closed pull request notices and what triggers them; reproduce each evidence line with a recording hc before changing anything.

## Decisions already made
- Ready notice guard, one declared place: send only if, on a re-read one refresh after the change was first seen, the ticket is still open, ready, approved and its pickup is unclaimed (not building, not held, not waiting on the owner). A ticket whose file is mid-change during a sync therefore settles first. Never send the same id twice while its state has not left and re-entered ready.
- Merged notice: docket cannot know which session ran the merge. Keep it, but only for a pull request that had an approval recorded by the window (the coordinator was asked to merge it) AND that the coordinator has not already been told about; reword so it demands nothing: '[docket] <repo> #N is merged.' If the pull request was merged within the same refresh in which its approval notice was delivered, still send once. Propose something better if you find one, with the trade-off, before building it.
- Catch-up for a newly started coordinator is unchanged: one list of what is ready, approved and unclaimed.
- State machine first: express the guard as states of a pending notice (Seen, Settled, Sent, Dropped) in the existing table style, pure step, effects as data.
- Tests with a recording hc: each evidence case; a real Go mark still notifies once; a dependency closing notifies once; a sync that rewrites a closed ticket file sends nothing; a ticket with a live build label sends nothing.
- No lint or protected file changes. Spec and README updated.

## Skills
diagnosing-bugs; principles (state-machine-skeleton); tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk (never drop a notice for a real Go mark).

## Done when
Acceptance holds; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: reproductions, the guard table, what you chose for merged notices and why, tests, commit SHAs, gate tail. Then send the path.
