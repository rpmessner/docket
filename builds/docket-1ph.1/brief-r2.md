# Brief: docket-1ph.1

## This build
- Ticket: docket-1ph.1
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-1ph.1 on feat/docket-1ph.1-step-mark
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): stepmark
- Base: e13c246c978a0b66b9be9b1e702f17956dfa0367
- Report: ~/dev/utils/docket/builds/docket-1ph.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-1ph.1 as the owner picked (Ticket mark): Your steps shows a step record the window can't read (written by a newer docket, or damaged) with the same Ticket mark warning style as docket-yz6 (#449, now merged): the list still loads, other steps show normally, that one says it can't be read with a hint to update docket, and Done and Cannot do aren't offered on it. Take before/after captures matching the picked pictures and gate.


## Read first
- `AGENTS.md`; `docket show docket-1ph.1` in `~/dev/utils/docket`. docket-yz6 (PR #449, unmerged) did the same for holds and questions: read its report `builds/docket-yz6/report-r2.md` and its approved pictures in `~/dev/utils/docket-assets/docket-yz6/` (Ticket mark) and reuse that warning style.


## Tickets
docket-1ph.1

## Skills
- `prototype` on branch `design/docket-1ph.1-unreadable-step` (start from yz6's branch `feat/docket-yz6-unreadable-hold` so the warning style is there); `design-pack`; `ux-critique` on every option.
- `verify-before-claiming`.


## Decisions already made
- Follow yz6's picked Ticket mark style; one option is enough unless there's a real fork about where the warning sits.
- d9w (#451, unmerged) folds Your steps into Needs you. Picture today's Your steps tab, and in report.md say how the same row would read in Needs you.
- Pictures go in builds/docket-1ph.1/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only. Report the options, change keys and recommendation in builds/docket-1ph.1/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-1ph.1 docket-q-7ca9373679d25b8e a0420221f4c6b618816a5d390592fff8ac7e5565ea98f9b9938217ab7a938db3 Ticket mark


## Done when
- Final gate, after merging the integration tip, from the main checkout's root: `cd ~/dev/utils/docket && timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.1 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Native before/after captures with made-up data in private headless Sway at the current tip and your head, in builds/docket-1ph.1/evidence/<change>/{before,after}.png with a manifest.json; put 'Captured: BASE HEAD' in report.md.
- Report sent as `[docket-1ph.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.1. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
