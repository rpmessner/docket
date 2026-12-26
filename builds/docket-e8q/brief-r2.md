# Brief: docket-e8q

## This build
- Ticket: docket-e8q
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e8q-mac-menus on feat/docket-e8q-mac-menus
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e8q-mac-menus
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-e8q/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On macOS, docket has a standard menu bar: a docket menu (Hide docket, Quit docket), an Edit menu (Cut, Copy, Paste, Select All) and a Window menu (Minimize, Close Window), each with its usual shortcut. This is the owner's pick "Standard menus" (docket-q-8aa392fa660f9733). Linux is unchanged.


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
