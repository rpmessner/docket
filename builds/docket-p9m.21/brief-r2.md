# Brief: docket-p9m.21

## This build
- Ticket: docket-p9m.21
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.21 on feat/docket-p9m.21-proto-route
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): protoroute
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.21/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.21: (1) a prototyping project's build that goes build→publish without review still reads type_prototyping on its passing gate at the pushed head; (2) a read-only CLI lookup, usable before any pull request exists, of a project's review routing (its type from owner settings plus the shared default-branch rules), matching what the verdict later applies.


## This round

Your pull request #473 conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved a lot since you published (latest: #489 capacity snapshots, #490 test notice isolation; the tip is in the cached origin ref, which is current).

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun scripts/gate.sh through closeout gate with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH. If it fails only on pull::observations::tests::records_pin_changes_..., rerun once (known flake, docket-p9m.19.8). If your change is visible, retake captures with before at the tip and after at your merged head.
3. Update the report with the merge commit, each conflict and how you resolved it, and the gate result at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-p9m.21` (including notes) in `~/dev/utils/docket`.
- docket-p9m.16's report (`builds/docket-p9m.16/`, merged as #460): the head-bound check entries, including the gate check that publish writes at the pushed head.
- The merge verdict evaluator and `Stages::load`; skills' sk-zss spec and sk-zss.2 report in `~/dev/utils/skills` for what dispatch will call.


## Tickets
docket-p9m.21

## Skills
- `tdd` at the verdict and CLI seams: the ticket's 'How to check' cases first.
- `principles` (one source of truth for routing: the lookup and the verdict share one function).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- First check whether p9m.16's head-bound gate check already closes part 1. If it does, add only the skip-review test and say so; if not, accept gate evidence on the move a prototyping build actually takes, and nothing wider.
- Production verdicts, guards, `docket pull show --json` v1, and who may write owner settings don't change; prove the production and personal verdict tests are unchanged. A failing gate, or a personal project, must not read type_prototyping.
- The routing lookup is additive and read-only; unknown or unreadable project type is reported as such, never as a default. Name the exact command and JSON shape in the report for skills to use.
- docket-p9m.20 (building now, t4t0) adds a read-only explanation beside the same verdict. Keep your change in your own functions; if you both need to edit the same evaluator function, tell me before you do.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md (RED/GREEN, gate, the lookup's command and JSON) and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.21 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.21 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.21 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.21. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
