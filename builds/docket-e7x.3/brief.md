# Brief: docket-e7x.3

## This build
- Ticket: docket-e7x.3
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e7x.3-work-into-main on chore/docket-e7x.3-work-into-main
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.3-work-into-main
- Base: 87e8c8a9b6f5daa20a41e661927cf232ca594e51
- Report: ~/dev/utils/docket/builds/docket-e7x.3/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Everything installed on the desktop is on `main` again. The owner merged pull request 416 (main is the work branch again) at `4b438090`, but it carried the old work branch only up to `5577bb76`. Today's four merges (#469, #492, #493, #494), ending at `87e8c8a9b6f5daa20a41e661927cf232ca594e51`, are on `origin/feat/docket-dnc.37.3-split-desk` and not on main. This build produces the one branch whose pull request into `main` brings them over, gated. That is the first slice of docket-e7x.3; it stops there.


## Read first
- `AGENTS.md`; `docket show docket-e7x.3` in `~/dev/utils/docket`, including the instruction note 4b2cabe9b7d2.
- `docs/coordinator.md`, Branches and folders.
- `git log --oneline --first-parent origin/main..origin/feat/docket-dnc.37.3-split-desk` in your worktree (cached refs are current; you can't fetch).


## Tickets
docket-e7x.3

## Skills
- No new tests: this is a merge. `verify-before-claiming`.


## Decisions already made
- Your branch starts at `origin/main`. Run `git merge --no-ff origin/feat/docket-dnc.37.3-split-desk`. A trial merge of the two tips reported no conflicts. If it conflicts for you, stop and tell me with hc send; don't resolve by judgment.
- After the merge, `docket.toml` must have no `work_branch`, `work_branch_epic` or `work_branch_until` line (main's version). Say what it contains in the report.
- Check `git diff origin/feat/docket-dnc.37.3-split-desk HEAD --stat` and `git diff origin/main HEAD --stat` and report anything on either side that the merge dropped. Nothing may be lost from either tip.
- Do not attempt the rest of docket-e7x.3 (the updater's history check, the rejected reason in the machine tab). That is a later build on this ticket.


## Scope and boundaries
- The merge commit only. No other edits, no formatting, no ticket changes.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Builds now target `main`. Running siblings: docket-xg4.35 (pull request card) and docket-e8q (Mac menu capture script); neither is merged by you.
- Change nothing on work_mac and contact no terminal there.


## Browser checks
None.


## Design
None: nothing a user sees changes


## Done when
- `git merge-base --is-ancestor 87e8c8a9b6f5daa20a41e661927cf232ca594e51 HEAD` and `git merge-base --is-ancestor 4b438090 HEAD` both succeed, and the worktree is clean.
- Final gate from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-e7x.3 report] PATH` with the merge commit, both diff stats and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e7x.3-work-into-main. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
