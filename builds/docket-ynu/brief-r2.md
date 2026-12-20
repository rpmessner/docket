# Brief: docket-ynu

## This build
- Ticket: docket-ynu
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/phoneinbox on feat/docket-ynu-phone-inbox-spec
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): phoneinbox
- Base: c314d2df61865feccc134c2da6867d15e3f8397c
- Report: ~/dev/utils/docket/builds/docket-ynu/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Spec first, no product code: write the spec and design pack for a docket inbox terminal program that runs as a Herdr terminal, signals 'needs you' through the Program Status Protocol, and lets the owner answer questions, finish steps and Approve a pull request at its exact head from Herdr's phone app. The owner approves the spec before any build.


## This round
The owner answered your two decisions on docket-q-e57cc6a5d76ff1d7: "yes yes", both as recommended (see `docket show docket-ynu`, Notes):
1. Phone writes need an account and environment only the owner can use, unreachable by agents, and stay off on today's shared setup until that separation is proved.
2. Pictured design questions show on the phone as "Review in Docket on desktop" with no pick, still counted as needing you; other question kinds and step outcomes stay answerable on the phone; pull requests still need the window's checks.

Also from the Notes: the phone check gave no usable result, so Herdr's app notifying for a blocked terminal (open or in the background) is unverified and the spec must not rely on it.

1. `git merge origin/feat/docket-dnc.37.3-split-desk` (tip 9d4c274f; your cached ref has it).
2. Fold both answers and the notification caveat into docs/specs/phone-inbox.md and its design pack, marking each decision (user). Remove the pending-decision wording.
3. Re-run the statechart check and the doc link check. Write report-r2.md with what changed and the spec and pack paths for the owner's spec approval, and send me its path. Don't push.

## Read first
- tickets/docket-ynu.md (Touches has the phone app facts read 2026-12-19)
- hc --skill and herdr-app --skill (Program Status Protocol, OSC 7501, terminals)
- how the window records owner answers, step outcomes and Approve today (crates/docket-window and docket-core question/pull approval; docket pull show)
- docs/specs/merge-strategy.md and skills docs/specs/merge-types.md (Approve at the current head is the rule this must keep)
- ~/.claude/skills/tight-spec/SKILL.md section 4 and ~/.claude/skills/design-pack/SKILL.md
- AGENTS.md


## Tickets
docket-ynu

## Skills
- tight-spec
- design-pack
- verify-before-claiming


## Decisions already made
- Deliverable: docs/specs/phone-inbox.md (tight-spec format) and docs/specs/phone-inbox.design.md (design pack, with terminal-screen mockups of each state as text captures). No product code.
- The inbox writes through docket's existing owner paths only; it is never a second approval writer. Approve is pinned to the head shown and refused if the head moved, then the list redraws.
- State how the program proves it runs as the owner (same user, owner's SSH through Herdr), and what an agent terminal is refused. Flag any doubt as an open question for the owner rather than deciding it.
- Probe, don't guess: confirm OSC 7501 behaviour with hc on this desktop in a throwaway terminal you start and stop. Questions only the phone can answer (background notifications) go in the report as an owner step to try.
- Send open questions for the owner to the coordinator as one numbered round, each with a recommendation.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, run from the main checkout after merging the integration tip (gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ynu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-ynu report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ynu --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/phoneinbox. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
