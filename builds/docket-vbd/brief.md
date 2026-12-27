# Brief: docket-vbd

## This build
- Ticket: docket-vbd
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-vbd-stalled-asks on fix/docket-vbd-stalled-asks
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-vbd-stalled-asks
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-vbd/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-vbd: `docket stalled` accounts a Go ticket as waiting on the owner, not stalled, when its blocker root is in Backlog and an open owner step or question names that root or the root's epic.


## Read first
- `AGENTS.md`; `docket show docket-vbd` in `~/dev/utils/docket` (it has the reproduction).
- `crates/docket-core/src/stalled.rs` (line ~500, the "which is in Backlog" reason), and how stalled reads foreign blockers and owner asks today.
- Reproduce first: `docket stalled --json` in `~/dev/dotfiles` (dot-uef.6 to .9, root sk-ax0.1 to .4); `docket step show sk-s-75f067ee50574496 --json` in `~/dev/utils/skills` (an open step on sk-hcd, with evidence `sk-ax0`).


## Tickets
docket-vbd

## Skills
- `tdd` at the stalled accounting seam (docket-core tests), plus one CLI test.
- Tests:
  - a Backlog root named by an open step's ticket or evidence, or whose epic is named, is accounted as waiting on the owner with the ask's ID;
  - the same through an open question;
  - no ask, or a closed, answered or withdrawn one, stays stalled as today;
  - an ask in another repo (the root's repo) counts.
- `diagnosing-bugs` (reproduce first), `code-review`, `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Match on the ask's ticket, or its evidence, naming the root or one of the root's ancestor epics. Read asks in the root's own repo.
- Use an existing accounted kind if one fits (e.g. waiting on you); add a new kind only if none does, and list it in `docket contract --json` (the dotfiles Stop hook reads stalled).
- Don't change `docket hold`'s refusal.


## Scope and boundaries
- In: docket-core stalled accounting and its tests, the contract output if a kind is added. Out: hold, the window.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-q9m.1, docket-q9m.2 (question/step and instruction code, contract output), docket-n0r.5 (window), docket-ivk, docket-std.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
Small.
- The tests above pass. `docket stalled --json` in `~/dev/dotfiles`, using this build's binary, shows dot-uef.6 to .9 as waiting on the owner (quote it).
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vbd --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report at the report path in the `pr` skill's format, then `## Review notes`. Send `[docket-vbd report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vbd --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-vbd-stalled-asks. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
