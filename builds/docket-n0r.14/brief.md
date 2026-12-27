# Brief: docket-n0r.14

## This build
- Ticket: docket-n0r.14
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.14-review-skip on feat/docket-n0r.14-review-skip
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.14-review-skip
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-n0r.14/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-n0r.14: `docket pull show --json` refuses a merge (approved false, with a reason) when, at the pull request, docket's rules say review applies but the build's stage log shows review skipped as risky. The JSON keeps its six keys. The rule matches skills' sk-04s.10 refusal in `closeout.py approved`.


## Read first
- `AGENTS.md`; `docket show docket-n0r.14` and `docket show docket-n0r.3` in `~/dev/utils/docket`.
- skills' rule: `docket show sk-04s.10` in `~/dev/utils/skills`, and its branch or merged code in `~/dev/utils/skills/skills/dispatch/scripts/closeout.py` (search "risky" and the review skip in `approved`). If sk-04s.10 isn't merged, read its worktree or ask the coordinator for the exact rule. Match it exactly, including whether the owner's Approve at the pinned head overrides the refusal.
- How pull show decides today: `crates/docket-core/src/pull/` (the verdict, `settings_allowed`, the receipt/stage-log reads, carry-forward), and `docket repo rules` (`crates/docket-cli/src/rules.rs`, `crates/docket-core/src/rules.rs`) for the review row with `--pull`.
- How a build's stage log records a skipped review (`loop.md` Stage log lines; `loop_record.py` in skills).
- `.agents/skills/verify-merge/` (its cases and how to add one).


## Tickets
docket-n0r.14

## Skills
- `tdd` at the pull verdict seam, plus CLI tests with stubbed pulls.
- Tests: refused when review applies at the pull request and the log shows it skipped as risky; approved when review ran, or doesn't apply; an unreadable rules answer or stage log refuses; JSON keys unchanged (exactly six); the owner's Approve case matches sk-04s.10.
- `verify-merge` skill: add cases for this refusal.
- `code-review` (Risk: merge policy, wire format), `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Six keys only: {version, pull, head, approved, reason, approved_at}. The refusal shows as approved false and a `reason` naming the skipped review.
- Approval carry-forward and `settings_allowed` keep working as they do.
- No project follows settings yet; nothing is exposed today.


## Scope and boundaries
- In: docket-core pull verdict, docket-cli pull show, tests, verify-merge cases. Out: `repo rules` output, skills, the dotfiles hook (dot-3fl reads the verdict).
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-n0r.12 (contract), docket-q9m.1, docket-q9m.2, docket-vbd, docket-075, docket-cfm, docket-n0r.5.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass.
- Final gates, run once from the main checkout's root, in this order:
  - `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.14 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`
- Report: the rule as built, where it matches sk-04s.10 (quote it), test names, verify-merge cases, commit SHAs, gate output. Send `[docket-n0r.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.14-review-skip. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
