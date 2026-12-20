# Brief: docket-6sw

## This build
- Ticket: docket-6sw
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/pairwire on feat/docket-6sw-pairing-exchange
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): pairwire
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-6sw/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-6sw: carry the pairing exchange between the approving and recording windows over the far transport, so both pairing sheets show the same code, both confirm, and both trust stores pin each other; cancelling or expiry on either side pins nothing. The exchange also carries each machine's name, and unpairing really destroys the key.


## Read first
- `AGENTS.md`; `docket show docket-6sw` (all notes) in `~/dev/utils/docket`; `docs/specs/signed-far-approval.md`; docket-6wr's reports under `builds/docket-6wr/` (the exchange trait it wired to 'unavailable', and the no-op key destroy); how docket-4bo.12 and 4bo.15 added and reviewed far operations.


## Tickets
docket-6sw

## Skills
- `tight-spec` for the operations proposal; `principles` state-machine-skeleton: the pairing exchange (offer, contribute, compare, confirm, pin, cancel, expire) is a state machine, so declare it as data with a pure step, using docket-fsm.
- `tdd`: two scratch docket instances in one test (no second machine needed), gate opened only inside the test.
- `security-audit` (focused review of the new wire surface), `code-review`, `verify-before-claiming`.


## Decisions already made
- Two phases. Phase 1: write the new far operations (names, request and reply shapes, who may call them, replay and expiry rules, what a cancel or timeout leaves behind) into docs/specs/signed-far-approval.md, plus the state table. Send me that section as one numbered question round with your recommendations; the owner reviews the operations before you implement them. Keep reading and preparing tests while you wait.
- Phase 2, after the owner's answer: implement exactly the approved operations and wire 6wr's exchange trait to them.
- The approval protocol (docket-vbl) is unchanged, and the rule 1 gate stays closed in production until docket-sh3.6 (sh3 is parked by the owner); tests open it only in scratch.
- Unpair must destroy the key for real: replace the no-op destroy in the production key provider, or report plainly what the platform can't guarantee.
- No visual change: the pairing sheet's look is 6wr's and stays; it just stops reading 'unavailable'.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gates: scripts/gate.sh plus the verify-merge unit tests if you touch anything they cover. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6sw --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-6sw report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-6sw --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/pairwire. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
