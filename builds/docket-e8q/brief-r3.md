# Brief: docket-e8q

## This build
- Ticket: docket-e8q
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e8q-mac-menus on feat/docket-e8q-mac-menus
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e8q-mac-menus
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-e8q/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On macOS, docket has a standard menu bar: a docket menu (Hide docket, Quit docket), an Edit menu (Cut, Copy, Paste, Select All) and a Window menu (Minimize, Close Window), each with its usual shortcut. This is the owner's pick "Standard menus" (docket-q-8aa392fa660f9733). Linux is unchanged.


## This round
The coordinator is t5cg. The Mac checks session ran your head b7b07e67 on a Mac (isolated clone, scratch home, made-up data): all menu captures and the accessibility presses of Minimize, Close Window, Hide and Quit pass. One defect: after Hide, then unhiding docket without clicking its window, Minimize and Close Window do nothing until the window is clicked. The window is not key after unhide, and those rows dispatch through the focused window, so they silently do nothing. A menu row that does nothing is a bug. `main` is now 6ee38e4a (pull request 504 merged); cached `origin/main` is current.

1. `git merge origin/main`, then rerun `menu_bar::tests` and `desktop::shortcuts::tests`.
2. Fix it so Minimize and Close Window act on docket's window when docket is frontmost but no window is key (after unhide, or any time focus is lost inside the app). Prefer making the unhidden window key again (the normal macOS behaviour) if GPUI allows it; otherwise route those rows to the app's frontmost docket window. Edit rows (Cut, Copy, Paste, Select All) may keep needing a focused field. Add a test for the no-key-window case that fails before your fix.
3. Linux unchanged: no menu, keyboard mappings untouched.
4. Final gate once, from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e8q --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
5. Report to ~/dev/utils/docket/builds/docket-e8q/report-r3.md with the final head, what changed and why, and `## Review notes`; include the exact keyboard shortcuts per menu row (the owner will press each on the Mac). Send `[docket-e8q report] PATH` to t5cg. Don't push. I then ask the Mac checks session to repeat the Hide-then-unhide case at your head.

Running siblings: docket-xg4.35 (pull request cards), docket-ys4, docket-nwi.35, docket-e7x.4, docket-nwi.30, docket-nwi.40, docket-nwi.42, docket-2tn.

## Read first
- `AGENTS.md`; `docket show docket-e8q` in `~/dev/utils/docket`.
- `docket question show docket-q-8aa392fa660f9733 --json` for the three approved pictures (`docket-menu`, `edit-menu`, `window-menu`), captured on a Mac from the prototype.
- The prototype: local branch `archive/design/docket-e8q-menu-bar` (head e572bd7a), also on origin as `design/docket-e8q-menu-bar`. `builds/docket-e8q/report.md` in the main checkout says what it did and what the Mac run printed. It is a prototype: port the working logic, leave the scaffolding.
- `docs/specs/macos.md` and `docs/specs/mac-routine.md`: how macOS behaviour is specified and how a Mac check is requested.


## Tickets
docket-e8q

## Skills
- `tdd` at the seams the prototype already found: `menu_installation_uses_shared_bindings` in `docket-window` and `desktop::shortcuts::tests` in `docket-platform`. A menu item and its key binding come from one shared table, so a shortcut can't drift from its menu entry.
- `verify-before-claiming`. What only a Mac can show goes under Not verified with the exact command for the Mac session.


## Decisions already made
- Exactly the three pictured menus and items. No About, Settings or Help item; macOS adds its own entries (AutoFill, Start Dictation, Emoji & Symbols, Fill, Center, Enter Full Screen, Move & Resize, Full Screen Tile, the window list) and those are not ours to add or remove.
- Builds never open or capture a window on macOS and never contact work_mac. The coordinator asks the work_mac docket session to run `scripts/mac/check.sh --full` and the capture script at your exact head; you only provide the head and the command.
- Keep `scripts/mac/capture-menu-prototype.py` and `.swift` working at your head with the overlap logging (owner, layer, bounds only): the Mac session reruns them for the pull request's pictures. `scripts/` is a protected folder, so list every file you touch there in the report; the owner approves it on the pull request.
- Evidence for the pull request is the Mac capture at your final head, which I collect. There is no "before" picture: docket had no menu bar. You don't write a manifest.


## Scope and boundaries
- The macOS side of `docket-platform` and the menu installation in `docket-window`, their tests, and the two capture scripts. Other protected files (lint tables, `guard/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) stay untouched; if the platform boundary test must change, stop and ask.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (4b438090), the work branch again; it does not yet contain today's merges. When I tell you main moved: `git fetch origin main && git merge FETCH_HEAD`, before the final gate.
- Running sibling: docket-c9s.2 (footer coordinator popover). It does not touch platform code.


## Browser checks
None.


## Design
docket-e8q docket-q-8aa392fa660f9733 85c7ce48acbecaff92a8f5b01532a841d6b2da38337fe4b957ee28bbd0e6b30d Standard menus

## Done when
- The menus and their shortcuts are installed on macOS from one shared table, with the tests above passing on Linux; Linux behaviour and key bindings are unchanged.
- Final gate from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e8q --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-e8q report] PATH`, with a `Visual change:` line per change key, the exact commands for the Mac session, the protected files touched, and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e8q --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e8q-mac-menus. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
