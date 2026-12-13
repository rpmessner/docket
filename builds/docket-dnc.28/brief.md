# Brief: docket-dnc.28 — Timeline: one-commit tickets measure idleness from their last note or created date

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-fallback on feat/docket-dnc.28-idle-fallback. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.28 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.28 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: e090cde9a75facd578698a24c84be07e7dc60496 (branch feat/docket-dnc.26-open-evidence: main plus answer feedback, Timeline, notice fix and evidence opening, all reviewed).

## Goal
Ryan accepted question docket-q-28d705f75f3e63b8: on the Timeline a ticket whose file has a single commit is idle since its last note, or since created when it has no note, not since that commit. On dotfiles the weeks-old tickets must sort above the day-old ones.

## Read first
AGENTS.md (including Scratch windows: workspace 15, silent, close and verify); `docket show docket-dnc.28`; builds/docket-dnc.24/report-r2.md (ages facts) and report-r3.md (Timeline); crates/docket-core/src/ages.rs; crates/docket-window timeline module.

## Decisions already made
- The raw facts never change: last_commit, commits and idle_days keep their meaning in `docket ages` and `ls --ages`. Add one derived fact in core, computed in one place, e.g. effective_idle_days with its basis (commit | note | created), and expose it in the JSON and as an extra column or marker in the text table; the Timeline's ordering, idle bar and Idle / Age column all read that one value. Record the name you chose.
- Rule: commits == 1 → basis is last_note if present, else created. commits >= 2 → commit. Unknown history (nulls) → unchanged behaviour. A last note dated after the single commit still counts as the note.
- The one-commit mark stays; the legend or a tooltip says what the bar now measures for those rows. `--idle-over N` keeps filtering on the raw idle_days unless you find that surprising in use: say which you chose and why.
- No new dependency. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Skills
tdd at the pure core function and the Timeline layout function; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Tests cover each row of the rule and ordering; on ~/dev/dotfiles (read only) the weeks-old one-commit tickets sort first: give the first eight rows by id and idle only (no titles: dotfiles is private, docket is public); `scripts/gate.sh` passes; one capture of a scratch window on docket's own tickets in builds/docket-dnc.28/evidence/; no scratch window left open (state the check).

## Report back
What changed, the chosen names, the dotfiles ordering (ids and numbers only), review findings, commit SHAs, gate tail, a `## Try it` block. Then send the report path.
