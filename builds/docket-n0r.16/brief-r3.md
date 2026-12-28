# Brief: docket-n0r.16

## This build
- Ticket: docket-n0r.16
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.16-install-setting on feat/docket-n0r.16-install-setting
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.16-install-setting
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-n0r.16/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.16: let the owner choose the install setting (Always, Only for risky changes, Never) in the Install row under **After the merge** on the project settings screen, built exactly as the picked design "A: build as drawn".


## This round
Tip merge of main at 5147a8d6492cb21d91028c12e933b669b0d3845c into https://github.com/rpmessner/docket/pull/642 at c20c1d3219989d4ea223f0677c3fd4cd87d8f525 failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-window/src/view/picker/settings.rs
    Auto-merging crates/docket-window/src/view/picker/settings/draw.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/view/picker/settings/draw.rs
    Auto-merging crates/docket-window/src/view/picker/settings/say.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-window/src/view/picker/settings/draw.rs'

## Read first
- `AGENTS.md`; `docket show docket-n0r.16` and `docket show docket-n0r` in `~/dev/utils/docket`.
- The picked design: `builds/docket-n0r.16/report.md` in the main checkout and its pictures (`docket question show docket-q-af973dcd76e04533 --json`, under `design_options["A: build as drawn"]`): install-1600, preview-1600, no-command-1600, install-800. Match them pixel for pixel; the owner is picky about crops and alignment.
- Spec `docs/specs/project-settings.md` (decision 12: install) and design pack `docs/specs/project-settings.design.md`.
- The install setting from docket-n0r.13 (`builds/docket-n0r.13/report.md`, merged in #629): its values, template defaults (all Always) and preview wording `Install: Always → Only for risky changes`.
- The settings screen: `crates/docket-window/src/view/picker/settings/` and its tests; how the Try it and Approve rows are wired.


## Tickets
docket-n0r.16

## Skills
- `tdd` at the settings view-model seam: choosing each value marks the row changed against the template; **Use this** returns the draft to Always; Save writes `install` through the existing store; the preview shows the install line; a project with no install command shows the explanation and no controls.
- `ux-critique` on the captures against the picked pictures; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Built as drawn: the same choice controls, Template + **Use this**, changed pill, preview and Save as the other rows. "Only for risky changes" uses the same risk checklist as the other rows. Never means nothing installs after a merge.
- Leave the inherited header-count and dark-theme amber conventions as they are (the design report names them). Don't fix them here.
- No tab bars. One control does one thing.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-nwi.22 (live-week note and README), docket-n0r.8 (design round, custom steps on the same screen; pictures only), docket-n0r.7 and docket-n0r.9 (merge rounds touching settings and the ticket page). Open PRs touching settings: docket-n0r.6 (history).
- Captures: made-up data in a private headless Sway, never the owner's real window. Same widths, theme and data as the design pictures.


## Browser checks
None.


## Design
docket-n0r.16 docket-q-af973dcd76e04533 86500998f34fe83451531f8c1947283e0a60f76ec4e9b112f896e6a4acdd1970 A: build as drawn

## Done when
- The view-model tests above pass and were seen failing first.
- `builds/docket-n0r.16/evidence/` (in this worktree) holds before/after PNGs for each change in the picked option (install-1600, preview-1600, no-command-1600, install-800), captured at the final base and head, with `manifest.json` per the `pr` skill.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.16 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with try-it steps for the owner (what to open, what to change, what they should see), the captures compared with the picked pictures, and `## Review notes`. Send `[docket-n0r.16 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.16-install-setting. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
