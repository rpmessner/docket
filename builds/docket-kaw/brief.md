# Brief: docket-kaw — A build that carries two tickets shows both as building

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-twotix on fix/docket-kaw-two-ticket-builds. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-kaw question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-kaw/report.md, not inside this worktree. Then run `hc send t1 "[docket-kaw report] /home/rpmessner/dev/utils/docket/builds/docket-kaw/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 8a98a5fe6e1fcd6ec9d9ab802d582851862de54d (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
When one build session works on two tickets, docket shows both as building. Read `docket show docket-kaw` (ticket file is in this worktree, uncommitted: commit it first).

## Evidence
2026-12-13: a build launched with `--label ticket=dot-o0t` and briefed for dot-o0t and dot-509 left dot-509 as 'unclaimed' in `docket ready --go --json` and 'claimed, nothing running' in check. Herdr labels are key=value, one value per key.

## Read first
AGENTS.md; how docket reads Herdr (`ticket=<id>` labels) for pickup and for check; `hc label --help`, `hc run --help` and `hc get` output for what a label value may contain (probe on a terminal you start yourself: can a value hold a comma? is there a length limit?).

## Decisions already made
- One label, several ids: `ticket=a,b` (comma-separated, no spaces). Every id in the list counts as building for pickup, check, the Board's Building column and build counts (a session still counts as one build against a limit). The first id is the primary one where a single id is shown.
- If hc refuses commas in a label value, stop and tell the coordinator what it does allow.
- Ids are validated against the repo's prefix; unknown ids are ignored with no error.
- Tests with the recording hc stand-in: two ids, three ids, a list with an id from another repo, whitespace tolerated, the single-id case unchanged.
- README and docket --skill say how to label a two-ticket build. No lint or protected file changes.

## Skills
tdd; verify-before-claiming; code-review against the base: Standards, Spec, Risk.

## Done when
Acceptance holds; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: the probe result, what changed, tests, commit SHAs, gate tail. Then send the path.
