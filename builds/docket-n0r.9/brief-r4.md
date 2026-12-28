# Brief: docket-n0r.9

## This build
- Ticket: docket-n0r.9
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.9-settings-sync on feat/docket-n0r.9-settings-sync
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.9-settings-sync
- Base: ba5498a30834db773d2bd0acc1049355d15c9e12
- Report: ~/dev/utils/docket/builds/docket-n0r.9/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.9: settings saved on one machine reach the owner's other machines through a small private repository, and the owner is asked when two machines changed the same setting. Build option A, which the owner picked: a badge beside History (Synced, Saved here only, N settings to decide) and, for anything but synced, a banner under the header; the disagreement banner names each setting, both values, which applies now, and two buttons.


## This round
Tip merge of main at 0d061683ebaf2460c65cac62e08e16584f37658c into https://github.com/rpmessner/docket/pull/633 at 79f7d3f597b427c8da3ed54b7ff3147775cd9ba8 failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-cli/src/args.rs
    CONFLICT (content): Merge conflict in crates/docket-cli/src/args.rs
    Auto-merging crates/docket-cli/src/args/tests.rs
    Auto-merging crates/docket-cli/src/catalog.rs
    Auto-merging crates/docket-cli/src/settings.rs
    Auto-merging crates/docket-cli/tests/guard.rs
    Auto-merging crates/docket-cli/tests/settings.rs
    Auto-merging crates/docket-core/src/pull/receipt/store.rs
    Auto-merging crates/docket-core/src/settings.rs
    Auto-merging crates/docket-core/src/settings/store.rs
    CONFLICT (content): Merge conflict in crates/docket-core/src/settings/store.rs
    Auto-merging crates/docket-platform/src/checkout.rs
    Auto-merging crates/docket-window/src/input_tests/projects/settings.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/input_tests/projects/settings.rs
    Auto-merging crates/docket-window/src/view/picker/settings.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-cli/src/args.rs'
    Recorded preimage for 'crates/docket-core/src/settings/store.rs'
    Recorded preimage for 'crates/docket-window/src/input_tests/projects/settings.rs'

## Read first
- `AGENTS.md`; `docket show docket-n0r.9` (checklist) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 35, 36, 41, 42, 50) and design pack `docs/specs/project-settings.design.md`.
- The picked design: `builds/docket-n0r.9/report.md` and its `Image:` lines (drawn on a mockup before the settings screen existed), and `docket question show docket-q-9f3783d66dae7568` (picked A).
- The real settings screen, merged in #624: `crates/docket-window/src/view/picker/settings/`; its header already says "Saved here. Not on your other machines yet." The settings store in docket-core.


## Tickets
docket-n0r.9

## Skills
- `tdd`: the sync state machine as a `docket_fsm::machine!` table (synced, saved here only: no repository or offline, disagree, sync failed); combining different settings changed on two machines; the same setting changed on both: the stricter applies meanwhile and a question is open; offline save then later sync; before a merge without Approve, fetch once, and on failure use the last good copy; agents still refused after the move to the repository; per-machine exceptions.
- `verify-before-claiming`, `code-review` (Risk: persistence, the repository format, concurrency, owner-only writes), `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option A as drawn, adapted to the real screen's header. No tab bars; one control does one thing (Keep buttons only answer the question; the step's control still edits the setting).
- Creating the private repository is one owner step (decision 50). The screen does not create it: in "no repository yet" it says settings stay on this machine and points to the step. Don't build a create button. If you need the repository's location or name format decided, ask me.
- Settings repository writes are owner-only, like project settings; agents are refused (the dotfiles guards key on docket's data folder: if the repository lives elsewhere, say exactly where in the report so the guard can follow).
- Projects that exist on one machine only keep their settings there. Moving projects over (docket-n0r.10) doesn't wait for this.
- Made-up machine names only in pictures and tests; never real host, account or machine names.


## Scope and boundaries
- docket-core (sync, store), docket-cli (status and the owner's choice when two machines disagree), docket-window (badge, banners), `docket contract --json` for new commands. No real remote: tests use local bare repositories under `/var/tmp`.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only (no heredocs, `sed -i` or `cat >>` in the worktree).
- Running siblings: docket-n0r.6 and docket-n0r.7 (design rounds on the settings screen and ticket page), docket-n0r.13 (install setting), docket-n0r.15 (model defaults page and Projects menu entry).


## Browser checks
None.


## Design
docket-n0r.9 docket-q-9f3783d66dae7568 9f517305f8e45737202f52383086d45a6ff6b5dd582d51549eba08b16d0294a1 A: status in the header, question in a banner (mockup)

## Done when
- The tests above pass and every checklist item on the ticket holds.
- Captures before (cached `origin/main` build) and after, same size, theme and data, for each picked change: `docket-n0r.9/synced-1600`, `here-only-1600`, `disagree-1600`, `here-only-800`, `disagree-800`. Crop like the mockups. Unique basenames. Write `builds/docket-n0r.9/evidence/manifest.json`. Compare each to its mockup and list every difference.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with what changed, test names, captures, `Captured: <base> <head>`, a `## Try it` block, the owner step text for creating the repository, and `## Review notes`. Send `[docket-n0r.9 report] PATH` to report-r2.md.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.9-settings-sync. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
