# Brief: docket-1ph.15

## This build
- Ticket: docket-1ph.15
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.15-issue-chat-banner on fix/docket-1ph.15-issue-chat-banner
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.15-issue-chat-banner
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-1ph.15/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On the desktop, the window stops showing "Issue chat unavailable" on every screen, and Chat about this works again. That machine's launcher already starts issue chats, so the window must accept it. Separately, docket's installer must accept the full launcher declaration that skills will write. Ticket: docket-1ph.15 (`docket show docket-1ph.15`, including its 2026-12-23 note).


## Read first
- `docket show docket-1ph.15`.
- `crates/docket-core/src/issue_chat.rs` (`LaunchSupport::read`, `LauncherDeclaration`), `crates/docket-window/src/issue_chat.rs` (`launcher`, `issue_chat_notice`) and docket-1ph.11's change (54b6bfd1, fb113c28).
- `scripts/consumer_contract.py` `declaration_version` (bf174c23): today it accepts only a one-pair `{"version":N}` file.
- The skills half, sk-xr6.73, will write `~/.config/docket/consumer-contract/launcher.json` as `{"version":1,"issue_chat":true,"executable":"<realpath of coordinator-start>"}`. It does so only after its check passes against the installed docket, and only if that executable's `--help` lists `--issue`.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-1ph.15

## Skills
- `tdd` at the `LaunchSupport::read` seam, with a temporary home and a fake `coordinator-start`:
  - With no declaration and a launcher whose `--help` lists `--issue`: issue chat is supported, with no notice.
  - With no declaration and a launcher without `--issue`: one notice, no Chat button (1ph.11's case).
  - With the full declaration from sk-xr6.73: supported.
- `scripts/consumer_contract.py`: a test that `declaration_version` reads the full shape, and still rejects bad files.
- `verify-before-claiming`.


## Decisions already made
- Prefer the declaration when it exists. Without one, ask the resolved launcher's `--help` rather than assuming no support.
- The notice's wording must name something the owner can actually do. Write it with `ui-patterns` and quote old and new in the report. A wording-only change is fine without pictures; a layout change is not, so stop and ask t5cg first.
- `scripts/` holds protected files, and this pull request is where the owner approves them. If a hook refuses an edit, stop and send t5cg the refusal text, including any fingerprint it prints. Don't work around it.
- Never write to the real `~/.config`; tests use temporary homes.


## Scope and boundaries
In: `crates/docket-core/src/issue_chat.rs`, `crates/docket-window/src/issue_chat.rs`, `scripts/consumer_contract.py` and their tests.
Out: anything in the skills repo; the Mac.
Running siblings: docket-p9m.25 (window pull cards), docket-c9s.9 (window Board/Graph), docket-nwi.52 (slots). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Main 7a422b75 fails two window pull-card tests until docket-p9m.25 lands. If they're the only gate failures, report with the gate log and don't touch them.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above fail before and pass after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.15 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the old and new notice text, and `## Review notes`. Send `[docket-1ph.15 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.15-issue-chat-banner. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
