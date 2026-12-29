# Brief: docket-q9m.1

## This build
- Ticket: docket-q9m.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-q9m.1-ask-reuse on feat/docket-q9m.1-ask-reuse
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-q9m.1-ask-reuse
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-q9m.1/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-q9m.1: `docket question new` and `docket step create` reuse an open matching ask instead of filing a second record, under the checkout lock, and release a hold that a new ask replaces. This is the rule `ask.py` keeps today. The verbs and flags are listed in `docket contract --json` for the dotfiles guards.


## Read first
- `AGENTS.md`; `docket show docket-q9m.1` and `docket show docket-q9m` in `~/dev/utils/docket`.
- Today's rule: `~/dev/utils/skills/skills/dispatch/scripts/ask.py`, the whole file (331 lines), especially `pending`, `same_ask`, `norm`, `record_kind`, `file_or_reuse`, `checkout_lock`/`repo_lock`, the `docket release` call, and `require_step_machine`. Its tests in `~/dev/utils/skills/skills/dispatch/scripts/` (search for ask tests).
- Docket's question and step code under `crates/docket-core/src/` and `crates/docket-cli/src/` (question new, step create), its existing lock helpers, and `docket contract --json` (its source in docket-cli).
- sk-hcd's plan: `docket show sk-hcd` in `~/dev/utils/skills` (chain: docket ships, dotfiles guards accept both forms, skills switches with a forwarding script).


## Tickets
docket-q9m.1

## Skills
- `tdd` at the CLI seam (docket-cli integration tests) and the core function that matches asks.
- Tests: the same ask filed twice returns the first record (exit and JSON say it was reused); a different ask files a new one; two processes filing the same ask at once make one record; a new ask on a held ticket releases that hold; step create's machine rule matches ask.py's; `docket contract --json` lists the verbs and new flags.
- `code-review` (Risk axis: wire format, concurrency), `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Match ask.py's rule exactly: same kind, same normalized fields as `same_ask`. Reuse is the default, so the skills switch can call docket directly. If an opt-out flag is needed, name it in the report.
- The JSON for a reused ask is the existing record plus a field saying it was reused. Keep existing fields unchanged.
- Nothing calls this until skills switches (sk-ax0.1); ask.py stays as is.


## Scope and boundaries
- In: docket-core and docket-cli question/step filing, the contract output, tests. Out: question formats, the window, ask.py.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-n0r.5 (settings screen and Projects menu, window), docket-ivk (publish filter), docket-std (research note).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-q9m.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report: what changed, test names, the contract entry, anything in ask.py's rule docket could not match, commit SHAs, gate output. Send `[docket-q9m.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-q9m.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-q9m.1-ask-reuse. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
