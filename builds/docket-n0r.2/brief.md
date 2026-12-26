# Brief: docket-n0r.2

## This build
- Ticket: docket-n0r.2
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.2-settings-cli on feat/docket-n0r.2-settings-cli
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.2-settings-cli
- Base: 72d3ad7662d28d4fcd24d9de359dd894ee4e8f97
- Report: ~/dev/utils/docket/builds/docket-n0r.2/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
The owner can change a project's settings from the command line: show, change, preview, save and restore an earlier version, with each version recording who, when and why. A command saves a build's rule copy. No project follows the settings yet: every project's behaviour is unchanged.


## Read first
- `AGENTS.md`; `docket show docket-n0r.2` (its notes carry two agreements with the dotfiles guard), `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 1-5, 35 this machine only, 36-40, 43, 50, and the save rules) and design pack `docs/specs/project-settings.design.md` (data table, entity diagram, flows). Both owner-approved; follow them.
- `crates/docket-core/src/rules.rs` (from docket-n0r.1, merged in #602): `Settings`, `Settings::template`. The stored format must express what `Settings` holds, so later tickets can feed `rules::answer` from it.
- `docket guard paths --json` and `crates/docket-core/src/consumer_contract.json` (`guard_paths_keys`); how owner-only commands are marked today (`owner_commands`, `owner_flags`).


## Tickets
docket-n0r.2

## Skills
- `tdd` at the settings store and the preview: a table of before and after settings against the preview's stricter-now and looser-later split; a change whose direction is not obvious counts as looser; a save writes exactly what the last preview showed; nothing saves while settings can't be read; unreadable settings give the last good copy and its age, and with no copy everything needs Approve; a docket update alone changes no project's settings.
- CLI tests in a temporary HOME with temporary `XDG_DATA_HOME` and `XDG_CONFIG_HOME`: never write the real ones (the dotfiles guard protects them and will refuse you).
- `codebase-design` for the store's interface; `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Every settings path (settings repository or store, local exceptions, rule copies, release records) lives under `$XDG_DATA_HOME/docket` or `$XDG_CONFIG_HOME/docket`. Rule copies never sit in build worktrees.
- `docket guard paths --json` gains key `settings`: a list of absolute paths, everything at or under each entry protected. Add `settings` to `guard_paths_keys` in the consumer contract.
- Saving and restoring are owner commands (agents cannot save settings): mark them like other owner-only commands so the guards refuse agents. Saving the build's rule copy is the exception the spec names (docket at build start); follow the spec.
- The format carries a version number from the start.
- Do not add the merge verdict reason `settings_allowed` here: no project follows settings yet. The dotfiles guard already knows the name for when a later ticket returns it.
- This machine only; other machines come later.


## Scope and boundaries
In: docket-core settings store and preview, docket-cli commands, guard paths, consumer contract, tests.
Out: the window's screen (a later ticket), any project following settings, other machines, skills scripts.
Running siblings: docket-s24.1, s24.2, s24.3 (window GitHub reads). No shared files expected. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The ticket's five checks are covered by tests that pass, and the How to check works in a scratch project under a temporary HOME (show the commands and output in the report).
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the commands, the stored format (with its version), where files live, the guard paths and contract change, test names and `## Review notes`. Send `[docket-n0r.2 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.2-settings-cli. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
