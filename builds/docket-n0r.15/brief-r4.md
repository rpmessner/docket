# Brief: docket-n0r.15

## This build
- Ticket: docket-n0r.15
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.15-model-build on feat/docket-n0r.15-model-defaults
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.15-model-build
- Base: 9fc4a0af8f82f4fdcea17a57fa65196d1c448f19
- Report: ~/dev/utils/docket/builds/docket-n0r.15/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.15: build the model defaults page as the owner picked (option A): one page for the whole machine, opened from a "This machine · Model defaults" row at the top of the Projects menu, with one choice each for builds, coordinators and chats, plus a command that shows and sets the same three choices. The next session of each kind starts on its default.


## This round
Tip merge of main at a64b0a6d3b26fa2214f522d7d9f86f391ae145d5 into https://github.com/rpmessner/docket/pull/627 at f77ffad3c81e2e1e0976ac399dd9d187b4edf3b6 failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-cli/src/catalog.rs
    Auto-merging crates/docket-cli/src/main.rs
    Auto-merging crates/docket-core/src/consumer_contract.json
    CONFLICT (content): Merge conflict in crates/docket-core/src/consumer_contract.json
    Auto-merging crates/docket-core/src/lib.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-core/src/consumer_contract.json'

## Read first
- `AGENTS.md`; `docket show docket-n0r.15` (checklist) in `~/dev/utils/docket`.
- The picked pictures (pinned at f67f2906): `builds/docket-n0r.15/report.md` and its `Image:` lines (entry, everyday, failed, limited, missing at 1600; everyday, failed, limited at 800 dark). The design pack: `builds/docket-n0r.15/evidence/design-pack.md`. The prototype: local branch `archive/design/docket-n0r.15-model-defaults` (read it, don't merge it).
- `docket question show docket-q-fd4677ba1c0914be` (picked A).
- skills `sk-0kq.4` (the defaults) and `sk-0kq.2` (harnesses without guards aren't offered for coordinators or chats): `docket show` them in `~/dev/utils/skills`. How dispatch picks models: `~/dev/utils/skills/skills/dispatch/models.md`, `launch.py model show`. The skills side that reads the defaults is a linked skills change: name in the report exactly what it must read (file, command, JSON) so the skills coordinator can file it.
- The Projects menu is being redrawn in docket-n0r.5 (option B, branch `feat/docket-n0r.5-settings-screen`, not merged). Put the entry row on whichever menu is on `origin/main` when you build, keeping it easy to move onto the new menu; say which in the report.


## Tickets
docket-n0r.15

## Skills
- `tdd`: core store and command (`docket … defaults show|set` or similar; owner only, agents refused the way other owner-only settings refuse), the list of models a machine can start per kind, fallback naming for a limited or missing model, the page's view model (everyday, failed save keeps edits, limited, missing) as a `docket_fsm::machine!` table.
- `verify-before-claiming`, `code-review` (Risk: owner-only writes, persistence), `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option A, as drawn. No tabs; one control per choice; "Running sessions keep their current model."
- A limited or missing model never stops a session from starting: the page names what starts instead and keeps the saved choice.
- Only the owner can change the defaults; agents are refused. Store them under docket's data folder, which agents can't write, like project settings.
- Leaves alone: running sessions, limit fallback, a per-build `--model`, usage tracking.


## Scope and boundaries
- In: docket-core (store, model list, fallback), docket-cli (command), docket-window (entry row, page), tests, `docket contract --json` for the new command and fields. Out: skills' launch code (the linked change).
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only.
- Running siblings: docket-n0r.5 (Projects menu and settings screen, window), docket-n0r.12 (contract), docket-n0r.14, docket-q9m.1, docket-q9m.2, docket-075, docket-cfm.


## Browser checks
None.


## Design
docket-n0r.15 docket-q-fd4677ba1c0914be 9e22db475220e68c429cf985036d167761de6bf1064377b53d52f0fb4716ece5 A: build as drawn

## Done when
- Window tests for the entry still pass on the new menu; the other seven captures are unchanged or retaken if the merge changed them (say which).
- Final gate, recorded at the final head: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report the new entry comparison against the mockup, and send `[docket-n0r.15 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.15-model-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
