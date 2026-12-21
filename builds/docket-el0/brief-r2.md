# Brief: docket-el0

## This build
- Ticket: docket-el0
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/dockbadge on feat/docket-el0-dock-badge
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): dockbadge
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-el0/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-el0: on macOS, docket's Dock tile shows a badge with the needs-you count (which the Command-Tab switcher shows too), cleared at zero and updated while the window is in the background. The count is the window's needs-you decisions total across all projects.


## This round
Close-out refused: a Specified visual change still needs before/after pictures in `builds/docket-el0/evidence/manifest.json`. The Dock exists only on macOS, so the work_mac docket session will take them, as it does for docket-e8q (see `scripts/mac/capture-menu-prototype.py` on branch `design/docket-e8q-menu-bar` for the pattern that work_mac already runs).

1. Write `scripts/mac/capture-dock-badge.py` (plus a Swift helper if needed) that, run from a checkout of your branch on a Mac:
   - builds docket into its own target dir and runs `docket ui` with a scratch HOME and made-up projects under /tmp, never touching the real registry or settings;
   - captures **only the docket Dock tile** (crop tightly to its icon; never the rest of the Dock, the desktop or other apps) in three states: no waiting items (no badge), 3 waiting, and 120 waiting (`99+`), plus the Command-Tab switcher cropped to the docket icon alone, if the system shows its badge there (if it doesn't, write a note and say so);
   - for `before`, runs the same fixture with a docket built from the base 9d4c274f (no badge);
   - reads the appearance but never changes it; stops without output if the scratch window can't come to the front; brings a window forward only briefly.
2. Change keys: `dock-badge-3`, `dock-badge-99-plus`, `dock-badge-cleared`, and `command-tab-3` if it applies. Write the manifest with those keys and the expected file paths under `builds/docket-el0/evidence/compare/<key>/{before,after}.png`.
3. Commit, re-run the focused tests and the gate, and tell me the commit; I'll push your branch and ask work_mac to run the script. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-el0` in `~/dev/utils/docket`. Find where the window computes its needs-you total, and the macOS side of docket-platform.


## Tickets
docket-el0

## Skills
- `tdd`: a unit test for the count-to-label mapping first (0 means no badge, large counts capped at 99+), and one that the badge follows the window's total as items arrive and are answered.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner described the look: 'the number of notifications appear over the icon in osx, in both the command tab & dock'. That's the standard Dock tile badge (NSDockTile badgeLabel); no other styling.
- The number is the one d9w's Needs you tab counts (owner decision docket-q-1d6b2a33924dd296, item 5): pull requests, questions, steps and Go approvals; unread mail is not counted. d9w is PR #451, unmerged: if its count helper isn't on your base, compute the same total from the same sources and say in report.md which you used, so whichever lands second can share one helper.
- Linux is unchanged: no Dock there. Keep the macOS code behind cfg(target_os = "macos").
- You can't run macOS here: compile-check what Linux allows and say plainly in report.md what work_mac must check (the Dock badge, the Command-Tab switcher showing it, clearing at zero). Don't build a second mechanism for Command-Tab unless work_mac shows the Dock badge doesn't appear there.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- Write report.md with the RED and GREEN runs, the gate result, and the work_mac checklist.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Specified: the owner described the look
> it'd be nice to have the number of notifications appear over the icon in osx
> in both the command tab & dock

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-el0 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-el0 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/dockbadge. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
