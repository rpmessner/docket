# Brief: docket-p9m.26

## This build
- Ticket: docket-p9m.26
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.26-project-type on feat/docket-p9m.26-project-type
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.26-project-type
- Base: d410f7c37eef79757698c2b721cc548ee17edde9
- Report: ~/dev/utils/docket/builds/docket-p9m.26/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-p9m.26 as the owner picked ("Type button beside Park (mockup)", docket-q-5c93c124f77c4d73): each project row in the window's project picker shows its type in a button beside Park. Opening it lists the types the skills factory table defines (plus Production), each with its plain-words merge rule; choosing one writes that type to this machine's project settings. A switch away from Production (or from an unknown type) asks the owner to confirm first, stating that agents can then merge that project's pull requests without Approve. No type set shows Production and says so; an unknown or unreadable type shows "Unknown type" as a warning, never as a choice. Plus an owner-only command for the same change, following `docket park --owner`.


## This round
Your report is accepted. Publish refused only because the pictures were taken at 27581adf and later commits touched files the comparison covers ("recapture the final comparison"). No code change is wanted.

1. Retake all 8 pictures with the same made-up data, crops, themes and sizes: before = a separate build of cached `origin/main` made outside this worktree (for example a `git worktree add` under `/var/tmp`, removed afterwards; never copy main's source into `.pi/`), after = your current head `7b86204a`.
2. Save them under `builds/docket-p9m.26/evidence/` with distinct names `before-<change>.png` and `after-<change>.png`, and write the manifest with those absolute paths. Update `Captured:` to the full SHAs of that main and your head.
3. The final gate already passed at this head; don't rerun it. Send `[docket-p9m.26 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-p9m.26` (all of it: How to check, Details, Risk).
- `builds/docket-p9m.26/report.md` (the mockup and how it was built); the prototype branch is archived as `archive/design/docket-p9m.26-project-type`: port the working logic, leave the throwaway parts.
- `project_merge_settings` and `registry` in `crates/docket-core/src/config.rs` (`projects.toml`, then `projects.local.toml` over it); `crates/docket-window/src/pulls/view/project_type.rs`; the project picker and Park in `crates/docket-window/src/`; how `docket park --owner` proves the owner and writes owner-only settings; skills `docs/specs/merge-types.md` (decisions 1 and 5).


## Tickets
docket-p9m.26

## Skills
- `tdd` at these seams: the settings write keeps comments and all other entries byte for byte; a local override file's type is the one shown and a change takes effect; `docket pull show` uses the new rule without a restart; no type shows Production; an unknown type is shown as unknown and is not offered as a choice; an agent shell can't change the type through the command or by writing the file; the confirmation appears only on a switch away from Production or unknown.
- The control's mode (closed, choosing, confirming, saving) is a small state machine: declare it as a table (`docket_fsm::machine!`), as the repo does elsewhere.
- `ux-critique` on the pictures; `ui-patterns` for wording; `verify-before-claiming`.


## Decisions already made
- Match the picked mockup at 764e86a1 (pinned pictures in the question), including the wording on the choices and the confirmation.
- Types come from the factory table, not a fixed list. Adding a staging type is out of scope.
- Changes no project's current type.


## Scope and boundaries
In: the picker control, the owner-only command and settings write, tests, docs naming the command. Out: what each type requires and how verdicts are computed; protected paths and one-way doors; other machines.
Running siblings: docket-ys4 (window: parking epics in the picker area; keep edits small and say which shared lines you touched). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Settings writes in tests go to scratch config folders only, never the owner's real settings.


## Browser checks
None.


## Design
docket-p9m.26 docket-q-5c93c124f77c4d73 e9812b845e5ab4562bf7cb8939baf21de8bcc8a85fd34d63e439aa77e94f88d6 Type button beside Park (mockup)

## Done when
- The tests above pass, and `verify-merge` (its unit tests and `verify-merge.py`) passes, since types decide merge verdicts.
- Pictures for each picked change (current-1198-dark, current-658-light, choices-1198-dark, choices-658-light, confirm-1198-dark, confirm-658-light, unknown-1198-dark, unknown-658-light): before = cached `origin/main`, after = your head, same made-up data, private headless Sway, tight crops. Write `builds/docket-p9m.26/evidence/manifest.json` as a list of `{"change":"docket-p9m.26/<name>","before":abs,"after":abs}` and put `Captured: <base> <head>` (full SHAs) in the report.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.26 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`; no owner names. Send `[docket-p9m.26 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.26 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.26-project-type. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
