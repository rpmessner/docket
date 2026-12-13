# Brief: docket-dnc.24 (slice 1) — age facts from the command line

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-ages on feat/docket-dnc.24-age-facts. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.24 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-r2.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.24 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-r2.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Report path for this slice: /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-r2.md (send that path). Ryan is asleep: decide ordinary choices yourself and record them. Never run `hc` with XDG_RUNTIME_DIR changed.

## Goal
docket can say how old and how idle each ticket is, as JSON, before any window work: the facts the triage designs need, whichever design Ryan picks.

## Read first
AGENTS.md; /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report.md (the design session's definitions and production notes) and evidence/collect.py (how the mock-ups computed the facts); docs/specs/docket.md (decisions on read commands, JSON output, 22b); docket-core repository and graph modules; crates/docket-cli catalog.rs and tests/help.rs.

## Decisions already made
- Facts per ticket: created; last_commit (date of the last git commit touching the ticket file); commits (how many commits touched it, so a single-commit import can be told apart); last_note (last dated bullet under ## Notes, if any); status_since (date the current status value was last set, from git history, null when not derivable); idle_days (days since last_commit) and age_days (days since created), both relative to a `--today YYYY-MM-DD` option defaulting to the local date; ready (as `docket ready` decides it); dirty (the working-copy file differs from HEAD).
- Surface: a new read command `docket ages [--json] [--idle-over N] [--status S] [--today D]`, sorted longest idle first; and the same fields available on `docket ls --json --ages` if that is cheap. Text output is a compact table. Full help, examples and the walking help test. No thresholds or "stale" judgement in core: only facts and the filter.
- Git history is read with one batched git invocation per repo (not one per ticket), through `git` on PATH; a repo with no git history, a shallow clone or an untracked ticket yields nulls and never an error. No new dependency. Pure functions for parsing git output and notes, tested with fixtures; one integration test against a scratch repo built in the test.
- Stacked on origin/feat/docket-dnc.22-help-fixes. Other open branches touch catalog.rs and skill.txt: keep those edits additive. No window changes. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Done when
The command works on this repo and, read only, on ~/dev/dotfiles (compare a few values with evidence/tickets.json and explain differences); timing on dotfiles (about 100 tickets) is reported; `scripts/gate.sh` passes.

## Report back
What changed, sample output (docket's own tickets only in the report), timing, tests, review findings, commit SHAs, gate tail. Then send the report path.
