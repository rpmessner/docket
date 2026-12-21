# Brief: docket-1ph.2

## This build
- Ticket: docket-1ph.2
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-1ph.2 on feat/docket-1ph.2-owner-boundary
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): ownerwall
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-1ph.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-1ph.2: (1) a written proposal for the owner-account and Herdr-core separation that makes phone writes safe, per decision 2 of docs/specs/phone-inbox.md; (2) a scratch proof of that boundary with real distinct access contexts and no production records; (3) docket's owner-boundary check, which reports proved or not proved with a reason, from operating-system and Herdr access controls only. Phone writes stay off; nothing on the owner's machine changes.


## Read first
- `AGENTS.md`; `docket show docket-1ph.2` in `~/dev/utils/docket`.
- `docs/specs/phone-inbox.md` (decision 2, the verification plan and Ask-first boundaries) and `docs/specs/phone-inbox.design.md`.
- `hc --skill` and Herdr's access model: how a core decides who may attach or inject input.


## Tickets
docket-1ph.2

## Skills
- `tdd` for the boundary check: the not-proved cases first.
- `security-audit` (focused review of the boundary and the check).
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Never sudo, create or change OS accounts, keys, SSH or Herdr config, or agent access on this machine; those are ask-first in the spec. Distinct access contexts for the proof must come from something that needs no root and changes nothing outside your worktree and scratch dirs (for example rootless user namespaces or a rootless container, if available). If a real proof can't be done that way, stop and send me what it needs: I'll turn it into an owner step. A same-UID unrestricted agent session never counts as a passing negative test.
- The check fails closed: unproved, unknown or unreadable means not proved. It must never rely on a terminal label, process name, SSH environment, --owner or agent hooks. Pin each of those with a test that it alone can't make the check pass.
- The proposal is a document for the owner: what changes on their machine, step by step, what it protects against and what it doesn't, and how to undo it. Save it with `docket doc path` under the ticket and link it from report.md. The owner decides; don't present it as done.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md (proposal path, proof results with how each access context was made, RED/GREEN, gate) and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-1ph.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.2. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
