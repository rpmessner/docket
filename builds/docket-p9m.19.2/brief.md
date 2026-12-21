# Brief: docket-p9m.19.2

## This build
- Ticket: docket-p9m.19.2
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.19.2 on feat/docket-p9m.19.2-claims
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): claims
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.19.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.19.2 (slice B of the collision spec): when enforcement is switched on, both rank passes use the collision verdict from docket-p9m.19.1 (#467, merged); a grant claims its exact paths under the existing slot lock and carries them through launch, stop and PR handoff; one redemption per grant with safe recovery; the coordinator's capacity diagnostic names blockers. Enforcement stays off in real projects until the pilot review.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.2` and its parent docket-p9m.19 in `~/dev/utils/docket`.
- `docs/specs/collision.md` and its design pack, and `builds/docket-p9m.19/report.md` (the slice breakdown).
- `builds/docket-p9m.19.1/report.md` and `report-r2.md`: the verdict and history you build on.


## Tickets
docket-p9m.19.2

## Skills
- `tdd` at the CLI slots seam (`cargo test -p docket-cli --no-default-features --locked --test slots`).
- `principles` (state-machine-skeleton: grant, claim, redeem and release go in the slot machine's table, not beside it).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Enforcement is a local mode setting, off by default; with it off, actual grants must stay identical to today's. Prove that with the same fixture comparison p9m.19.1 used.
- Every 'How to check' line on the ticket is a required test: exact or unknown blocker uses no capacity and the next disjoint candidate runs; two readers or two redeemers can't win one claim; changed path, target or unreadable roster revokes an unused grant without a lapse penalty; uncertain launch keeps the claim, definite failure releases only an unused one; inactive overlapping pair finishes one at a time, never for new work or unknown claims; stop frees the slot but not unpublished edits; PR handoff has no gap. Merge verdict tests stay unchanged.
- Nothing is fetched under the machine lock; use snapshots made outside it. Leave tickets, holds, merge policy and the merge verdict alone. Dispatch-side changes (launch.py) are out of scope: report what dispatch needs as a proposal for me to route to skills.
- Nothing a user sees changes in the window; the capacity diagnostic is CLI text. If you find you need a window change, ask me first.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md with RED, GREEN, the gate and the actual-grant comparison, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.2. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
