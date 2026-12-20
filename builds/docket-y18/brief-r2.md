# Brief: docket-y18

## This build
- Ticket: docket-y18
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/repeatask on feat/docket-y18-repeat-questions
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): repeatask
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-y18/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-y18: `docket question new` refuses an exact repeat (same ticket, title and ask) of an answered question and prints the earlier answer and its ID, filing nothing; an answer can be marked Always, which stores it as a standing answer shown (and refusing the filing) to any agent filing the same title and ask on any ticket.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 3abd2c9b), among them #459 (collision spec, docs), p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-y18` in `~/dev/utils/docket`; the question record, store and `question new` code (crates/docket-core/src/question*, crates/docket-cli/src/question*); `.agents/skills/verify-merge/SKILL.md`, since this changes the question record.


## Tickets
docket-y18

## Skills
- `tdd`: the CLI test in the ticket's How to check first.
- `verify-merge`: a new record field touches question replay and approval; run its unit tests and the full check, and update its projection only if the new field is part of it.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Exact match only: same title and ask text after trimming whitespace; any difference gets through. Withdrawn questions never match. Design questions are out of scope: only text, choice and confirm questions are checked.
- Standing answers apply across tickets in the same project; they never approve anything: a merge or Go confirm is never answered by a standing answer, and Always isn't offered on confirm questions.
- The Always choice in the answer form is a visible change: the owner specified the behaviour, not the look, so match the existing answer form's controls (a checkbox labelled 'Always give this answer' beside the submit button is the default) and capture before and after at 1198 dark and 658 light into evidence/manifest.json under change key answer-always. Made-up data only.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gates: scripts/gate.sh, `python3 -B -m unittest discover -s .agents/skills/verify-merge`, and the full verify-merge.py run against the local hooks and Pi guard. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Specified: the owner described the look
> refuse an exact repeat of an answered question and show the earlier answer

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-y18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-y18 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-y18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/repeatask. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
