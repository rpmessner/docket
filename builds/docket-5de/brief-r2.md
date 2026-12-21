# Brief: docket-5de

## This build
- Ticket: docket-5de
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/docket-5de on feat/docket-5de-requests-menu
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): reqmenu
- Base: 671c40a015c4ab38f7aec37f91845e89d9dcfa1c
- Report: ~/dev/utils/docket/builds/docket-5de/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-5de as picked: the top bar's repo request buttons become one 'N repo requests' button that opens a menu of them, so the bar never overflows or clips a label however many requests there are; match the picked pictures at 1198 dark and 658 light, closed and open.


## Read first
- `AGENTS.md`; `docket show docket-5de` in `~/dev/utils/docket`; the design round's report and pictures: builds/docket-5de/report.md and `~/dev/utils/docket-assets/docket-5de/` (request-buttons-* and request-menu-open-*, option Requests menu); its prototype branch design/docket-5de-top-bar (worktree ~/dev/utils/topbar) for reference only.


## Tickets
docket-5de

## Skills
- `tdd` on the window's layout and input tests: the clipping case from the design round fails first.
- `ui-patterns` for the menu's states (one request, several, none: no button).
- `ux-critique` on the after captures, `code-review`, `verify-before-claiming`.


## Decisions already made
- Build only the picked option. Chip centring (fixed by #407) and the Answered count (going away with d9w, #451) are out of scope.
- Keyboard: the menu opens with Enter/Space and closes with Esc, and focus returns to the button.
- Captures: before and after at 1198 dark and 658 light, closed and open, with made-up data in a scratch window on headless sway, and write evidence/manifest.json. Never capture or drive the owner's window.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN, the captures and the gate, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-5de docket-q-cdfec491d676f653 dd855549557f4c7003cffaf308e0180670ca21ee952e8d0d1ac29f0028a738dc Requests menu


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-5de --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-5de report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-5de --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-5de. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
