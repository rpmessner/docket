# Brief: docket-q9m.1

## This build
- Ticket: docket-q9m.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-q9m.1-ask-reuse on feat/docket-q9m.1-ask-reuse
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-q9m.1-ask-reuse
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-q9m.1/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-q9m.1: `docket question new` and `docket step create` reuse an open matching ask instead of filing a second record, under the checkout lock, and release a hold that a new ask replaces. This is the rule `ask.py` keeps today. The verbs and flags are listed in `docket contract --json` for the dotfiles guards.


## This round
Review findings on ba0fe713. The reuse, lock and contract work is good. Two gaps against ask.py need closing before skills can switch (sk-ax0.1):

1. **One ask per ticket.** ask.py refuses a *different* open ask on the same ticket ("already has open … withdraw it"). That is dispatch's rule: an open question, step or pull request is already the ask; to add a different one, withdraw it first. My brief's "a different ask files a new one" was wrong for ask.py's callers. Other callers of `docket question new` legitimately file more than one question on a ticket (design, review), so the default stays as you built it. Add an opt-in flag, e.g. `--one-ask`, on `question new` and `step create`. With it, a different open ask on the ticket is refused with ask.py's message, exit code and stderr. Reuse of the same ask still works. List the flag in `docket contract --json`. Tests: with the flag, a different open question or step is refused; the same ask is reused; without the flag, behavior is unchanged.
2. **The open pull request as the ask.** You matched the PR-URL hold, but not ask.py's in_review check (`pending` in ask.py, around lines 165-200, and the stalled/in_review read it uses). With `--one-ask`, a ticket whose pull request is open (in review) must refuse a new ask the same way ask.py does. If docket can't see that without a network read, say exactly what ask.py reads and use the same local source. Test it.

Keep everything else. Rerun `review-start` is the coordinator's job; just commit, rerun the gate and report.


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
- Tests above pass, plus the existing ones.
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-q9m.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report the new flag, its contract entry, test names and the passing head. Send `[docket-q9m.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-q9m.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-q9m.1-ask-reuse. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
