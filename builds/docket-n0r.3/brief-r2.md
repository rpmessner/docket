# Brief: docket-n0r.3

## This build
- Ticket: docket-n0r.3
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.3-settings-merge on feat/docket-n0r.3-settings-merge
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.3-settings-merge
- Base: 5f087a6b33158c66cfed5c9eac1b0d9b96761ec0
- Report: ~/dev/utils/docket/builds/docket-n0r.3/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A project that follows settings merges by its approval setting: always wait for the owner's Approve, wait only for risky changes, or never wait except for one-way changes and protected folders. Docket's merge answer returns the verdict reason `settings_allowed`, with why, only when the settings allow it at the pinned head; the owner's Approve still wins whenever given; when docket can't tell, it asks.


## This round
Review of report.md at 977d5646: accepted in substance. Two gaps before publish, both because this change decides what merges without the owner:

1. **The owner's Approve wins.** Add a test on a followed project: settings say wait (for example `approve=always`, or a risky change under `risky`), the owner's receipt is at the pinned head, and the answer is `owner_approved`, approved. Also the reverse: an owner receipt for an older head does not turn a settings "wait" into approved. Today this holds only by structure (`typed_approval` acts on `Missing|Stale`); make it a test.
2. **verify-merge covers `settings_allowed`.** Extend `.agents/skills/verify-merge/verify-merge.py` cases so the real guards (dotfiles `merge-approval.py` and pi house-guard) are exercised with: `settings_allowed` approved at the pinned head (guard allows the pinned merge); `settings_allowed` for a different head (guard refuses); a followed project that waits (`missing`, guard refuses). Keep the six JSON keys.

Also, in the report: say what a `risky` project does when "Pull requests over 800 lines" is ticked, given size is always unreadable today (does every pull request then wait?). If yes, say so plainly; I'll file the forge line-count follow-up.

Leave the "No project follows these settings yet" texts for docket-n0r.10.


## Read first
- `AGENTS.md`; `docket show docket-n0r.3` (its notes carry three follow-ups from docket-n0r.2) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md`: decisions 6-11 (approval), 37, 38 (stricter of rule copy and current), 41, 44, 46, and acceptance checks 3, 5 and 6. Design pack `docs/specs/project-settings.design.md`. Both owner-approved; follow them.
- `crates/docket-core/src/rules.rs` (`rules::answer`, docket-n0r.1, #602) and the settings store, preview and rule copy from docket-n0r.2 (#608, `docket settings`).
- The merge answer: `docket pull show URL --json` (verdict reasons `records_only`, `type_personal`, `type_prototyping`, `approval_carried`) and the consumer contract `crates/docket-core/src/consumer_contract.json`.
- The guard agreement in docket-n0r.2's notes: reason `settings_allowed`, returned only when approved=true at the pinned head. The dotfiles guard already accepts that name. Skills side: sk-04s.1 and sk-04s.2 (skills PRs 382, 390) record the rule copy at build launch.


## Tickets
docket-n0r.3

## Skills
- `tdd` at `rules::answer` and the merge answer: a table of setting × risk ticks × pull request facts → verdict, covering the How to check (risky-only: a new dependency waits and says why; a plain fix merges).
- A property test: for any two rule sets, the stricter of the two never allows what either refuses (except the owner's exception for that ticket); lists combine (every risk tick and protected folder on either side applies).
- A ticket's type, Visual change answer and one-way mark only get stricter after the build starts, unless the owner changes them.
- Unreadable or unknown facts give "needs Approve", never "allowed".
- Run the `verify-merge` skill's checks: this changes merge approval policy.
- `codebase-design` where the answer reads settings; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Projects that have not moved over keep today's behaviour exactly.
- The owner's Approve at the exact head wins over settings.
- Rule copy and current settings combine as the stricter of the two (decision 38).
- The open pull request source for the settings preview (empty today, noted in docket-n0r.2) is needed here only if the merge answer needs it; if it is, say so in a question before building it.
- Restore while settings are unreadable stays refused.


## Scope and boundaries
In: docket-core rules and merge answer, the `pull show` reasons, consumer contract, tests.
Out: the window's settings screen (docket-n0r.5), other machines (docket-n0r.9), skills scripts, the dotfiles guard (it already knows the reason name; if it needs changes, report them).
Running siblings: none. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Never set a real project to follow settings; use scratch projects under a temporary HOME with temporary `XDG_DATA_HOME` and `XDG_CONFIG_HOME`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Both additions pass, and the same three gates as before pass at the new head, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`.
- Write report-r2.md with the new test names, the verify-merge cases, the 800-lines answer and the final gate output; send `[docket-n0r.3 report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.3-settings-merge. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
