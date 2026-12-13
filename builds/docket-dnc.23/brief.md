# Brief: docket-dnc.23 — core tests that kill the surviving mutants

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-mutants on test/docket-dnc.23-mutants. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.23 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.23/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.23 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.23/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
At least 95% of viable mutants in docket-core are caught by tests at public seams. Never run `hc` with XDG_RUNTIME_DIR changed. Ryan wants few interruptions: decide ordinary choices yourself and record them.

## Read first
AGENTS.md; /home/rpmessner/dev/utils/docket/builds/docket-dnc.11/evidence/mutants-missed.txt and mutants-timeout.txt (81 missed, 4 timeouts, from an earlier commit: line numbers may have moved); crates/docket-core and the tests in crates/docket-core and crates/docket-cli/tests.

## Decisions already made
- Your worktree starts from origin/feat/docket-dnc.22-help-fixes (the tip of the open stack). Another build is editing docket-core's question modules and the window on its own branch: add tests in new test functions or new test files; change product code only to fix a real bug a mutant exposes (report each), never to make a mutant unviable.
- Tests assert behaviour through public functions or the command line, not private structure. A mutant that is equivalent (no observable difference) is listed with the reason, not tested.
- Mutation runs: `cargo mutants -p docket-core --test-package docket-core --test-package docket-cli -j 4 --no-shuffle --output <dir under your worktree's target/>`. cargo-mutants is installed. /tmp has a per-user quota: keep output under target/, and remove old output folders between runs. Use `--file` or `--re` to iterate on one module at a time; do one full run at the end.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. No window changes.

## Done when
A full final run shows at least 95% of viable mutants caught, with every survivor listed and explained; `scripts/gate.sh` passes.

## Report back
At the standing-rules report path: before and after counts, tests added per module, any real bug found, the survivors and why, commit SHAs, gate tail. Then send the report path.
