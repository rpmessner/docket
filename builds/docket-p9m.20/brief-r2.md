# Brief: docket-p9m.20

## This build
- Ticket: docket-p9m.20
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.20 on feat/docket-p9m.20-verdict-explain
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): explain
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.20/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.20: a read-only explanation, from the existing merge verdict evaluator, of what a personal or prototyping pull request still needs at its exact head (project type, outstanding typed-route requirements, a positively identified refusal, and whether the head is already allowed), so docket-sux's picked Inline requirements design can show each missing item as a chip.


## This round

Your pull request #475 conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: #466 (p9m.13 pull rows), #470 (p9m.19.4 score-only week), #468 (1ph.1 step mark) and #471 (p9m.19.2 claims) just merged; tip now 28856c2b. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun scripts/gate.sh through closeout gate. Because docket-nwi.31 is still open, run tests and the gate with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH. If the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-p9m.20` (including notes) in `~/dev/utils/docket`.
- The merge verdict evaluator and its reader, including docket-p9m.16's check entries (merged as #460).
- docket-sux's picked design, docket-q-6b5085900809418f, and `builds/docket-sux/` (the consumer of this explanation).


## Tickets
docket-p9m.20

## Skills
- `tdd` at the verdict seam: each 'How to check' case first, asserting the explanation agrees with the verdict for the same inputs.
- `principles` (one source of truth: no second policy evaluator).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The explanation comes from the same evaluation that produces the verdict, not a parallel check. Merge policy, the verdict, `docket pull show --json` v1, approvals and guards don't change; prove the verdict tests are unchanged.
- Keep every 'unknown' distinct: unreadable project type isn't Production, an unreadable check isn't unmet evidence, unavailable policy or metadata isn't a refusal, and 'typed policy not evaluated' isn't 'allowed'.
- If the window or CLI needs to expose it, choose the smallest additive surface (for example a new JSON field or a v2 reader) and say which in the report; ask me before changing any existing output.
- Nothing a user sees changes in this ticket; docket-sux shows it. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md (RED/GREEN, verdict-agreement evidence, gate) and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.20 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.20 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.20 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.20. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
