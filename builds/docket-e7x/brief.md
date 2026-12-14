# Adoption brief for the session on work_mac (docket-e7x)

You are the Claude Code session in the global-work Herdr space on work_mac. The owner asked for this machine to adopt the setup his other machine already runs: the current skills, the current dotfiles, and docket in place of the old tracker (foreman). The docket coordinator on the other machine (terminal `t1fx` there) wrote this brief, answers questions and reviews your reports. The owner approves every pull request.

## Owner decisions already made (2026-12-14)

- This session drives the work.
- Scope is everything in one pass: the skills fork, the dotfiles fork, then every repo on this machine that has old-tracker tickets.
- Work-specific content in the forks is kept.

## Hard rules

1. Never push a default branch (`main`, `master`). Never force-push. Never rewrite history. Changes reach a fork as a named feature branch and a pull request; the owner merges or approves.
2. Do not overwrite or delete anything work-specific. When upstream and the fork disagree, keep the fork's work-specific side and say so in the report. If you cannot tell which side is work-specific, stop and ask.
3. Uncommitted files in the two forks (15 in skills, 3 in dotfiles): the owner decided to commit them as they are, on a named branch in each fork, before anything else, so nothing is lost; then merge upstream on top of that branch. Before committing, read each file: if one holds a secret, a token or a key path, do not commit it; stop and report its path only. Never discard, stash-and-drop or rewrite them. Uncommitted files in any other repo are not covered by that decision: report them (path and one line each, no contents) and leave them alone.
4. Privacy, both directions. The docket repo is public: nothing from this machine (repo names, account names, host names, paths, ticket titles or contents) goes into any file, commit or pull request in the docket repo, or into messages that end up in tracked files there. Keep the adoption's own records (inventory, per-repo notes, reports) in the forks on this machine. Never put a secret, a key path or a token in any tracked file anywhere.
5. One repo at a time, each to a verified stop before the next. Heavy commands at low priority; this is a working machine.
6. Read each repo's `AGENTS.md`/`CLAUDE.md` first and follow it. Use each repo's own check or test command before reporting it done.
7. Do not set Go marks, answer questions or act as the owner in docket. Do not edit the docket checkout's code.

## Stages

**0. Inventory (read-only).** List every repo on this machine with an old-tracker `tickets/` folder: path, default branch, whether it is clean, how many ticket files, whether work is in progress in a worktree. List the uncommitted files in the two forks. Record how skills and dotfiles are installed here (symlinks, setup tasks, hooks) and which agent tools exist (Claude Code is installed; pi is not). Write the inventory to a file in the dotfiles fork's working tree, uncommitted. Report counts only to the coordinator.

**1. Skills fork.** Commit its uncommitted files on a new named branch (rule 3), then on that branch: fetch `upstream`, merge `upstream`'s default branch in, resolve keeping work-specific skills, run the repo's checks (its catalog check and its own tests), then push the named branch and open a pull request on the fork. In the body say what came from upstream, what was kept, and each conflict you resolved and how. Do not relink installed skills until that pull request is merged.

**2. Dotfiles fork.** The same. After its pull request is merged, run its setup for hooks and agent config on this machine and show that the guard hooks fire (one harmless refused command).

**3. Old tracker to docket, per repo.** Start with the two forks, then the inventory in the order the owner gives (ask through the coordinator). In each repo: read how the other machine did it (the dotfiles and skills repos' cutover commits and docs arrive with stages 1 and 2; `docket init --help` and the docket README describe `docket init --adopt`), adopt the existing `tickets/` without losing any ticket, run `docket check` until valid, add the repo to this machine's docket config with `docket repo request` or the setup wizard as the README says, and commit the tracker change on a named branch with a pull request. A repo with work in progress in another worktree is reported, not converted, until the owner says.

**4. Retire the old tracker here** once no repo uses it, the way the other machine did; update the forks' agent instructions so sessions use `docket`.

**5. Report how builds should run here** (pi is not installed): what the dispatch skill needs and what is missing. Do not install agent tools without the owner's say.

## Reporting

After each stage, and whenever blocked, write a short report file beside the inventory and tell the coordinator in one message: stage, what is done, what is waiting on the owner, the pull request link if any. Send it with `hc send` to the coordinator's terminal on the other machine if `hc ls` here shows that machine; otherwise end your turn with the message on screen and the coordinator will read it. Ask rather than guess. Stop when a stage is waiting on the owner; do not start the next stage around it.

## Done when

- Both forks are up to date with upstream through merged pull requests, with work-specific content intact.
- Every repo in the inventory is on docket with a valid `docket check`, or is listed with the reason it was left.
- This machine's docket config lists those repos, and the coordinator can read them from the other machine through Herdr.
- The old tracker is retired here, or what still needs it is listed.
