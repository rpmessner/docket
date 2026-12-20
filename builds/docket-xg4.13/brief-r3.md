# Brief: docket-xg4.13

## This build
- Ticket: docket-xg4.13
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/aligned on feat/docket-xg4.13-aligned
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): aligned
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.13/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-xg4.13 as the owner picked: Aligned, so every Board section heading uses the Board's existing outer left edge and pull request card controls sit at one 16 px right inset; copy, section order, card height and actions stay the same.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 3abd2c9b), among them #459 (collision spec, docs), p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-xg4.13` and `builds/docket-xg4.13/report.md` (the Aligned pictures and 'What caused the drift') in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.13/`.


## Tickets
docket-xg4.13

## Skills
- `tdd`: rendered tests measuring the heading left edges and the card control right inset, failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Aligned on docket-q-a9f34aa5fa590ddf. Change only the edges pictured; anything else stays as it is and goes in report.md's open list.
- Unmerged neighbours: xg4.28 (#446) reorders Board sections and restyles Finished; xg4.35 (built, held) moves Copy number into the PR card header and trims card padding; xg4.36 (#442) changes outside-epic ID font. Touch only edge alignment, so whichever lands first, the other rebases cleanly; note any overlap in report.md.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- For the PR, write builds/docket-xg4.13/evidence/manifest.json (change, before, after per approved change key), and capture before on the integration tip you last merged, after on your head, into builds/docket-xg4.13/evidence/compare/<key>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.13 docket-q-a9f34aa5fa590ddf e9531281c697e9440e280bb5576487f18b7fcfb002a46fffe73cb82e8f3a85ba Aligned

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.13 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/aligned. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
