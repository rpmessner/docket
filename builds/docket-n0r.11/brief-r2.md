# Brief: docket-n0r.11

## This build
- Ticket: docket-n0r.11
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.11-pull-size on feat/docket-n0r.11-pull-size
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.11-pull-size
- Base: ff3339fb019f02d9e533e674e30bc3acde009d84
- Report: ~/dev/utils/docket/builds/docket-n0r.11/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A project set to wait only for risky changes, with "Pull requests over N lines" ticked, waits only for pull requests that really are that big: docket reads the pull request's added and removed lines. Unknown still counts as risky when the read fails.


## This round
Review of report.md at 7c17ce2f: accepted except one gap. I confirmed GitHub's files listing carries `additions` and `deletions` (live read of rpmessner/docket pull 611).

That same read shows every pull request published by `closeout.py publish` also carries the build's change documents under `builds/<ticket>/` (brief, report, pr.md, design-question.json, …): about 240 lines on pull 611. Counting them makes every pull request look bigger than the change. Leave files under `builds/` out of the size sum, the same way the records-only rule already treats change documents (find that rule and reuse its path test instead of writing a second one). A pull request whose only files are under `builds/` has size 0. Unknown counts on any counted file still make the size unknown; unknown counts on a `builds/` file don't matter.

Test: a pull request with 50 code lines and 400 lines under `builds/docket-x/` merges under a limit of 800; one with 900 code lines still waits.


## Read first
- `AGENTS.md`; `docket show docket-n0r.11` in `~/dev/utils/docket`.
- docket-n0r.3 (merged in #613): the size risk is `Fact::Unreadable` today; test `a_risky_project_with_the_size_limit_ticked_waits_on_every_pull_request`.
- Where `pull show` reads pull request facts from GitHub (`crates/docket-core/src/pull/` and the forge reads), and docket-s24's notes on GitHub use (`notes/2026-12-25-research-github-usage.md`).


## Tickets
docket-n0r.11

## Skills
- `tdd` at the merge answer: size under the limit merges, over waits and says why, read failure counts as risky.
- Add the lines to a read docket already makes; don't add a new GitHub call per pull request if a field on an existing one serves.
- Extend verify-merge's followed cases only if the guard-visible answer changes (it shouldn't: same six keys).
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- "Size" means added plus removed lines, as GitHub reports them.
- Unknown never loosens a rule.


## Scope and boundaries
In: the pull request facts read for `pull show`, the size risk, tests.
Out: other risk ticks, the window, skills scripts.
Running siblings: docket-n0r.4 (Go readiness, docket-core), docket-n0r.5 (settings screen design round). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Scratch projects only, under a temporary HOME with temporary XDG folders.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The new test passes with the earlier ones, and the same three gates pass at the new head, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.11 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`.
- Write report-r2.md with the path rule you reused, the test name and the gate output; send `[docket-n0r.11 report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.11-pull-size. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
