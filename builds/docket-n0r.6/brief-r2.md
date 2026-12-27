# Brief: docket-n0r.6

## This build
- Ticket: docket-n0r.6
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.6-settings-history on feat/docket-n0r.6-settings-history
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.6-settings-history
- Base: d02f13f66a3dc0b55b537eb8b63d813c083ed621
- Report: ~/dev/utils/docket/builds/docket-n0r.6/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.6: settings history and restore, and the states where settings can't be trusted, on the project settings screen, as the owner picked (option A: History takes the details pane, with Back to settings).


## Read first
- `AGENTS.md`; `docket show docket-n0r.6` (checklist) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 3, 40, 42, 43, 53) and design pack `docs/specs/project-settings.design.md`, plus `builds/docket-n0r.6/evidence/design-pack.md`.
- The picked pictures: `builds/docket-n0r.6/report.md` `Image:` lines (pinned at 1a88674d) and `docket question show docket-q-2422d9f16ec74c4c`. The throwaway prototype: local branch `archive/design/docket-n0r.6-history` (read, don't merge).
- The settings screen (`crates/docket-window/src/view/picker/settings/`, #624) and the settings store in docket-core (versions, `why`, last good copy).


## Tickets
docket-n0r.6

## Skills
- `tdd`: the screen's states as a `docket_fsm::machine!` table, including the ticket's diagram (Viewing, Unsaved, Preview → Unreadable on a read failure; back to Viewing, or Unsaved with edits kept); restore saves through the preview as a new version that records what it restored; unreadable shows the last good copy, its version and age, read only, no Save; no good copy means everything needs Approve; a save that finds newer settings shows a new preview, saves nothing, and asks which value to keep (stricter applies meanwhile); empty history has its own words; a template update previews what it would change and keeps owner-set values.
- `verify-before-claiming`, `code-review` (Risk: persistence and restore), `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option A as drawn. History entries say "You"; real dates; History shows as selected while open.
- The store refuses a restore while settings are unreadable: keep recovery browse-only there, as the report recommends.
- Everyday editing and owner-set values under a template update stay as they are.


## Scope and boundaries
- docket-core (store: history, restore, last good copy, stale save), docket-cli if a restore or history command is missing, docket-window (History pane, states).
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only (no heredocs, `sed -i` or `cat >>`).
- Running siblings: docket-n0r.9 (settings sync: the stale and disagreement states overlap; keep this ticket's stale-save preview and leave cross-machine sync to n0r.9), docket-n0r.7 (per-ticket rules), docket-n0r.13 (install setting), docket-n0r.15 (model defaults).


## Browser checks
None.


## Design
docket-n0r.6 docket-q-2422d9f16ec74c4c 43a9dc16655659fe24adb2b835878edf04bd5c76343098a6f20e34f93644a674 A: History in the details pane


## Done when
- The tests above pass and every checklist item holds.
- Captures before (cached `origin/main` build) and after, same size, theme and data, for each picked change: `docket-n0r.6/history-1600`, `empty-1600`, `restore-1600`, `unreadable-1600`, `no-copy-1600`, `stale-1600`, `template-1600`. Crop like the mockups. Unique basenames. Write `builds/docket-n0r.6/evidence/manifest.json`. Compare each to its mockup and list every difference.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.6 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with what changed, test names, captures, `Captured: <base> <head>`, a `## Try it` block, and `## Review notes`. Send `[docket-n0r.6 report] PATH` to report-r2.md.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.6-settings-history. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
