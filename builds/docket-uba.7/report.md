# docket-uba.7 — handover, do not install

## Gate follow-up — clean `874f19f9`

The Linux and macOS installer test fixtures read the current version from `crates/docket-core/src/consumer_contract.json`. Both suites reproduced the stale version 4 failure before the fix. No Rust or visual changes since `256db9acc`.

- `PYTHONPATH=scripts python3 -m unittest scripts/test_consumer_install.py`: 6 passed. The direct file invocation needs `PYTHONPATH=scripts`; discovery sets the import path itself.
- `python3 -m unittest discover -s scripts -p 'test_*.py'`: 116 passed.
- `python3 -B -m unittest discover -s scripts/mac`: 35 passed, 1 skipped.
- `git diff --check`, `scripts/guard-text.sh`, and the normal commit hook passed. Logs: `/var/tmp/docket-uba.7.round6.iwB8NW/script-tests{,-commit}.log`.

## Round 6 — Graph picture review, clean `256db9acc`

- **Graph map:** Ferry service (Idle) and Ramp renewal (Finished) no longer show Backlog badges. Both the project map and [All projects map](/var/tmp/docket-uba.7.round6.iwB8NW/visual/out/after-1642x685-graph-map-all-projects.png) render these epics as groups, not cards. The saved-board summary and counts are unchanged; the fallback still includes `approved`. The focused task still shows its real Backlog stage.
- **Needs you `?` is accurate for this fixture.** Neither fictional project has a forge remote. `fetch_pulls_in` cannot start a listing, so `pull_count` returns `None` because `Feed::waiting` has no rows. With zero known decisions and at least one unknown source, `decision_tally` renders `?`. In a separate copy, fake `gh` returned one valid open Harbor pull and an empty Garden listing. The same [Graph chip showed `1`](/var/tmp/docket-uba.7.round6.iwB8NW/visual/out/pull-proof-972x595-graph-map.png), and the Review desk showed the pull. A window test also drives this change on Graph. No picker behavior changed.
- **Pictures:** Rebuilt the normal CLI/window with `nice -n 19 cargo build -j 4 --locked -p docket-cli` in a separate target directory. Replaced the four Graph after images in `evidence/` (focus and map at 972×595 and 1642×685) using pristine fixture copies and private headless Sway. The `3f7a93e0` before images are unchanged. I inspected all four after images and the All projects map. Against `c70936fe`, the maps differ only where the two badges were; the focus images differ only in the phase of the animated In progress glyphs. No scratch window remains.

| Round 6 check | Result |
| --- | --- |
| `nice -n 19 cargo test -j 4 --locked -p docket-window --lib epic_map_grouping_tiles_have_no_board_stage` on `c70936fe` plus the regression test | Failed as expected: Idle and Finished reserved room for a badge in both scopes (`red-geometry.log`). |
| `nice -n 19 cargo test -j 4 --locked -p docket-window --lib -- epic_map epic_links --test-threads=1` | 5 passed, including the badge regression (`map-green.log`). |
| `nice -n 19 cargo test -j 4 --locked -p docket-window --lib -- graph picker input_tests::needs_you --test-threads=1` | 130 passed, including the Graph pull-count test (`focused.log`). |
| `CARGO_BUILD_WARNINGS=deny nice -n 19 cargo clippy -j 4 --locked -p docket-window --lib -- -D warnings` | Passed (`clippy.log`). |
| `cargo fmt --all --check`, `git diff --check`, normal commit hook | Passed. Installed `docket check` reported `valid: true` and no errors with the scratch registry (`commit-registered.log`). The first hook invocation lacked registered foreign blockers; rerun with `XDG_CONFIG_HOME` set to the scratch registry. |

Logs and the capture recipe are under `/var/tmp/docket-uba.7.round6.iwB8NW/`. Full checks remain with `t109m`; no full suite, push, or install in Round 6.

**Earlier narrow before correction:** `home658.sh` retook the real, unmigrated Home at 658×689 with `3f7a93e0` and the pristine fixture. `evidence/before-658x689-board-done-expanded.png` contains that Home screenshot. The [heading crop](658x689-board-headings-before-after.png) uses the opt-in preview on main and is report-only. After still shows Done expanded.

## Final verified builder head before picture review — `c70936fe`, all fixture branches merged

The final .14 commit `16c3af46` merged as `b5f73e924` without edits to its fixtures. All assigned test branches are in. `99f8838c0` only fixes lint in three builder-owned regression tests. `c70936fe` updates only the README. Production and the merged window and CLI integration fixtures are identical to `b5f73e924`. The worktree is clean. No push or install. **The coordinator still needs to run `scripts/gate.sh`; it was not run in this round.**

| Integrated check | Result |
| --- | --- |
| `nice -n 19 cargo test -j 4 -p docket-window --locked --no-fail-fast` | **974 passed, 0 failed, 0 ignored**, no compiler warnings (`r5-integrated-window.log`). |
| `nice -n 19 cargo test -j 4 -p docket-cli --no-default-features --locked --test connect` | **42 passed**, standalone (`r5-integrated-connect.log`). |
| `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` | Exit 0: six model, four lock, and three saved-rescheduling tests (`r5-integrated-slots.log`). |
| `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` | **15 passed**, exit 0. The largest search reached 410,204 states and 2,718,835 steps (`r5-integrated-collisions.log`). |
| `CARGO_BUILD_WARNINGS=deny nice -n 19 cargo clippy -j 4 --workspace --all-targets --all-features --locked -- -D warnings` | Exit 0 at the final source (`r5-integrated-clippy-r4.log`). Earlier lint runs caught a test missing its `#[cfg(test)]` module and three empty assertions needing equality; the fix leaves assertions and production behavior unchanged. |
| `nice -n 19 cargo test -j 4 --locked -p docket-core --test migration --test write_record` and `nice -n 19 cargo test -j 4 --locked -p docket-cli --no-default-features --bin docket owner_request_is_saved` | All seven affected tests passed after the lint-only edit (`r5-integrated-lint-core-tests-r2.log`, `r5-integrated-lint-owner-tests-r2.log`). |
| `cargo fmt --all --check`, `git diff --check`, installed `docket check --json` | Passed; `valid: true`, no errors (`r5-integrated-installed-check.log` and final commit hook `r5-integrated-lint-commit.log`). |

Window, Connect and both proofs ran at `b5f73e924` in that order. Logs are in `/var/tmp/docket-uba.7.w0Ft8P/`. Builds used four jobs, `nice -n 19`, and private XDG homes. The final production `rg` still found no retired switches or writers (`r5-integrated-old-flow-rg.log`). No scratch window remained.

### Visual evidence

| View | Before | After |
| --- | --- | --- |
| Graph focus, 972×595 | [Before](evidence/before-972x595-graph-focus.png) | [After](evidence/after-972x595-graph-focus.png) |
| Graph map, 972×595 | [Before](evidence/before-972x595-graph-map.png) | [After](evidence/after-972x595-graph-map.png) |
| Graph focus, 1642×685 | [Before](evidence/before-1642x685-graph-focus.png) | [After](evidence/after-1642x685-graph-focus.png) |
| Graph map, 1642×685 | [Before](evidence/before-1642x685-graph-map.png) | [After](evidence/after-1642x685-graph-map.png) |
| Main Home → Board with Done expanded, 658×689 | [Main Home](evidence/before-658x689-board-done-expanded.png) | [Board with Done expanded](evidence/after-658x689-board-done-expanded.png) |

All before pictures are from `3f7a93e0`. The four Graph after pictures are from `256db9acc`; the other after pictures are still from `c70936fe`. Both rounds used normal dev CLI/window builds and private headless Wayland. The Graph pairs show removal of batch Approve, approval preview/Undo, and Close epic controls; Round 6 also removes the grouping tile badges. The PR narrow pair shows main's unmigrated Home and the new Board with Done expanded. The [report-only heading crop](658x689-board-headings-before-after.png) uses the opt-in preview on main to demonstrate the clipping fix on a saved Board with ten In progress cards. The earlier retry-badge observation was from a different fixture and was not changed. The [Board Home, old Triage, and ask comparisons](#pictures) are below.

## Previous checkpoint — `113fc8d13`, Round 5 production and fixture merges

**Do not install.** Production cleanup is `4fb9b7747`. The branch is clean at `113fc8d13`, the narrow Board heading fix. The `.16` Graph/layout fixture merge is `162de1cb1` (`b4e40134`, 27/27 in its nine modules); it also brings `.14` through `4ee3630f`. The per-project desk focus fix is `fd1b5ffb9`. The `.15` CLI fixture merge is `d96884098` (`bcae9c14`). Earlier merges: `.14` Finished/Scope Card checkpoint `043b50b6` as `ed2e60808` and `.13` wake `611d6978` as `185ad98cf`. `cd9d235c5` ports the drawer and Graph unit fixtures. The remaining .14 work, full window suite, standalone Connect, slot/collision proofs, and the workspace gate still belong to the final combined head. No CLI integration or window fixtures were edited on this branch outside the requested merges.

- `76bc4b69`: the List coordinator chooser uses nonselectable text only for the width probe, avoiding a second GPUI lease of `Shell`. The painted chooser remains selectable and appears beside Start for an unlabelled local session. The three connection cases and explicit adoption went red, then all four passed in a scratch worktree at fixture checkpoint `16c18085`.
- `0f6c8cc8`: `new --owner-request` records `owner`, `owner_chat`, the Herdr terminal, and the filing timestamp. It does not store the quote or grant work. The production unit test went red with `invalid ticket option`, then verified saved Backlog, no Ready entry, a free slot, and no grant. It checks that blank quotes, a missing terminal, and the combination with `--provenance` are refused.
- `2b490829`: Graph map and focused navigation use the same saved descendant-card completion. An unfinished nested card prevents Finished, and a deferred epic does not join Finished. No grouping card is created and the rendering is unchanged. Both map tests and the Next/Previous regression went red and then passed against fixture checkpoint `8faf084d`.
- `f0f5a515`: a validated no-op ticket edit leaves the original bytes alone. The core regression went red on a stripped priority comment and green with the comment preserved. A real priority change still publishes.
- `fd1b5ffb9`: a project switch restores the saved active desk side at the current window width. On `4ee3630f` in scratch, `/` failed to focus the Answered search after switching away and back; the unchanged `/` and Escape assertions passed with the fix. Eight related desk, history, and stale-focus tests passed, and production window Clippy with `-D warnings` passed (`r5-stale-focus-{red,final,clippy}.log`). No style or test changes.
- `113fc8d13`: at 658px with Done expanded, the Board's equal-width lanes clipped **In progress**. The lane now gets just enough minimum width when the other lanes can share the rest; type, spacing within the header, and interactions are unchanged. [Before/after crop](/var/tmp/docket-uba.7.w0Ft8P/r5-board-heading.myXpHA/narrow-headings-before-after.png). The 1198px Board and List screenshots are byte-identical. The separate **Pull details unavailable** retry badge is visible in both captures and was left alone. All 12 saved-board/reveal tests and production window Clippy passed (`r5-board-heading-{before,after,clippy}.log`).
- Production cleanup removes the retired Go/Triage/Backlog writers, the board-active predicate and Ready fallback, old wire actions, and the owner-request pickup timer. The historical Go/Hold decoder, synthetic Step import, legacy notice/journal reading, and Graph's `saved_columns_view` display exception remain. Historical stores are untouched. The old-flow search found no retired controls or write entry points; the remaining Triage strings decode old sessions, notice records, or event journals.

| Round 5 command | Result |
| --- | --- |
| `nice -n 19 cargo test -j 4 --locked --no-fail-fast -p docket-cli` | At `d96884098`: **643 passed, 0 failed**, including 130 slot and 42 Connect tests. No compiler warnings. Connect ran as part of the full CLI suite, not standalone (`r5-combined-full-cli.log`). Installed `docket check --json` also passed on this head (`r5-uba15-installed-check.log`). |
| `nice -n 19 cargo test -j 4 --locked --no-fail-fast -p docket-core` | **653 passed, 0 failed**, including exact legacy message-approval Step import, nested Graph completion, and no-op Markdown writes (`r5-final-core.log`). Early iterations exposed references to removed test helpers; those were ported. No core or CLI source changed in the wake merge. |
| `CARGO_BUILD_WARNINGS=deny nice -n 19 cargo clippy -j 4 --workspace --lib --bins --locked -- -D warnings` | Passed on `185ad98cf` (`r5-combined-production-clippy.log`). Earlier runs caught the long connection function and disallowed `Result::ok`; both were fixed without lint exceptions. |
| `nice -n 19 cargo test -j 4 --locked -p docket-cli --no-default-features --bin docket owner_request_is_saved` | Red, then green. Final rerun passed (`r5-owner-request-red.log`, `r5-final-owner-request-r2.log`). |
| `nice -n 19 cargo test -j 4 --locked -p docket-core --test write_record` | Red on removed `# keep`, then green (`r5-no-op-{red,green}.log`). |
| `nice -n 19 cargo test -j 4 --locked -p docket-window --lib -- repo_conflict repo_resume_refuses_a_shell_that_started_a_foreground_job choose_live_session unlabelled_requires_click --test-threads=1` | Three panics and a missing chooser on `16c18085`; four passed with the fix in scratch (`r5-footer-red-r2.log`, `r5-footer-adopt-red.log`, `r5-footer-green-r2.log`). |
| Same window harness with `input_tests::wake::epic_map input_tests::wake::epic_links graph_arrows_follow_the_open_epic_after_it_finishes` | Three red on `8faf084d`; three passed with the fix (`r5-graph-board-move-red.log`, `r5-graph-arrows-red.log`, `r5-graph-board-move-green.log`). |
| `nice -n 19 cargo test -j 4 --locked -p docket-window --lib -- drawer::tests:: graph::tests:: --test-threads=1` | The two reported tests failed on `ed2e60808`; all ten module tests passed after the fixture ports (`r5-window-unit-fixtures-{red,green}.log`). The drawer uses a saved Done blocker, and Graph asserts the existing waiting light follows a saved Ready move. No rendering or ordering code changed. |
| Same window harness with all seven filters on the combined head | At `185ad98cf`, .14's older `finished.rs` and `scope_card.rs` still used removed APIs and blocked compilation (`r5-combined-focused-window-r2.log`); recompiling `docket-wire` cleared a separate stale shared-target artifact. After merging `043b50b6` as `ed2e60808`, **all seven passed** (`r5-combined-focused-window-r3.log`). The older .14 fixtures still emit seven warnings (unused qualifiers or helper); their final port and all-target lint are still pending. |
| `cargo fmt --all --check`, `git diff --check`, installed `docket check --json`, normal commit hooks | Passed. `docket check` returned `valid: true`, zero errors (`r5-combined-installed-check-r2.log`, at `ed2e60808`). |

Logs: `/var/tmp/docket-uba.7.w0Ft8P/`. The production search (`r5-old-flow-rg.log`) has no matches for the removed controls, settings, switches, or write APIs. The narrower compatibility log (`r5-legacy-rg.log`) shows the named Graph exception and historical session/notice/journal decoding.

To try the fixes in scratch, open List with an unlabelled local coordinator and check that **Use this one** sits beside Start. Close an epic's last saved card and confirm the map's Finished filter and focused Next/Previous include the epic without a card for it. Filing with `--owner-request` should show the attribution in the new ticket and leave Ready and capacity grants empty. No final workspace gate, standalone Connect, or proof scripts were run this round; those are checks for the combined head. The README's older stalled-work and Go-notice sections still need a pass before installation.

All builds used private XDG homes. Commit hooks used the installed `~/.cargo/bin/docket` and the scratch registry; no branch binary was placed on `PATH`. Both scratch window-test worktrees were removed. No owner window was opened or changed by this session. This round did not push or install.

## Earlier checkpoint — production head `1cbb51fc`, window fixtures split

**Not ready to install.** The worktree is clean at `1cbb51fca1f520b28b89cba938590ecd2ed9b9ae`. Do not edit the window test files: `t109m` assigned wake fixtures to docket-uba.13 and all other window fixtures (including shared helpers, shot and model tests) to docket-uba.14. Those builders started at `a112a075`; production, core/CLI tests and the old-flow search remain on this branch. Ask `t109m` before starting a full-suite run if ownership of the machine's suite slot is unclear.

`1cbb51fc` deleted the core hold writers, refresh/retirement loops and hold-based owner Step read. The reader now locates an open Step by the Blocked card's exact saved target, and only for that ticket. The one-time codec and synthetic Step import stay; valid old reasons and targets are copied, unrecognized records are ignored without changing their files. Slot-wait reasons are refused by board waits instead of pretending a ranked wait is a blocker; the focused test was red before the port with a saved Ready → Blocked move. Graph's normal look was not restyled. No window test file changed after the split. The old fixture calls to `hold`, `release` and `owner_hold` were routed to `t109m` for both window builders; current full window test compilation depends on those ports.

| Check | Result |
| --- | --- |
| Sequential full core and CLI at the split baseline (`r5-split-full-docket-*.log`) | Core **656 passed, 34 failed**: only old `go` and `slot_holds` targets. CLI **575 passed, 90 failed**, in 15 targets; failures are listed at the end of `r5-split-full-docket-cli.log`. Both exited 101. The runner has exited. |
| `cargo test -j 4 --locked -p docket-core --test migration --test slot_holds` | 4 + 2 passed after replacing the legacy-control tests with saved-move and migration checks (`r5-holds-focused-final.log`). Full core has not been rerun on this head. |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test ticket_state migration_keeps` | 2 passed with the read-only codec: exact binding Stop and synthetic Step import (`r5-holds-import-r2.log`). |
| `cargo clippy -j 4 --workspace --lib --bins --locked -- -D warnings`; `cargo clippy -j 4 -p docket-core -p docket-cli --all-targets --no-default-features --locked -- -D warnings` | Both passed on the last production slice. Full workspace all-target Clippy passed at `a112a075` only; needs rerun after the fixture merges. |
| `cargo fmt --all`, `git diff --check`, normal commit hook | Passed; hook used the scratch project registry. No push, install, or owner window work. |

**Next:** finish deleting legacy Go/Triage/Backlog write chains in `repository/{write.rs,write/*,store.rs}` and `board_active()`/legacy Ready reads. Preserve `Ticket::add_note` (currently at the bottom of `write/triage.rs`), `write_record`, migration's exact historical Go decoding and synthetic Step import, and the historical notice-book codec. Before removing a public test-only legacy API, send its window test callers to the two builders via the coordinator. Port the 15 red CLI targets rather than reviving removed commands; see the split runner logs and preserve active approval, Stop, questions, Step, slot and lifecycle cases. `saved_columns_view` is still Graph's named exception. Final full suites, Connect, proof scripts and old-flow search are not complete.

## Split checkpoint at `a112a075`

**Not ready to install.** Coordinator `t109m` split verification and cleanup: the main builder owns production, core/CLI tests and the old-flow search; docket-uba.13 owns `input_tests/wake.rs` and `input_tests/wake/`; docket-uba.14 owns the other window fixtures, shared input helpers, shot tests and model tests. They branch from `a112a075`. Only the main builder is currently cleared to run full core then CLI; no full window suite without the coordinator's go-ahead.

- `cd07dd63`: removed the window pickup/Go queue, hold snapshots and Ready/Go notice replay. Control summaries use saved cards, the current slot line and Stuck diagnostics. Historical notice rows remain unchanged; exact pull approval, send-back and answer delivery stay live. A gate-stalled card retains holder, terminal and command details in the control summary. Window fixtures now cover the offscreen Ready project pull poll, linked Step, send-back delivery and the single Stuck row from a stale gate.
- `43d2fd45`: deleted the core pickup projection and old stalled ledger. Retained the legacy wait codec under `legacy_hold.rs` and the synthetic owner-step import. Replaced retired CLI pickup tests with a saved wait test: foreign-to-card Step refused, linked Step blocks clearance until withdrawal, and no hold file is written. Terminal pull observations still notify the window without filing a Step. The migration fixture exercises first-load placement, an unchanged second load and the exact approved head.
- `5576e3c7`: Research results and build-limit click tests use the live Review desk and List controls; shared fixture project switches use the Board picker.
- `a112a075`: Jev selects saved Ready cards; fake-scoring, overrides, timeouts and the CLI credential tests remain. Usage-limit observations select saved cards and the CLI still distinguishes pi, agy and Codex stops. Removed legacy Wake variants, kept pull and grant notices and historical decoding. Core Graph tests now seed columns without changing production Graph rendering. The old settings cannot start work, and their history is unchanged.

Focused evidence in `/var/tmp/docket-uba.7.w0Ft8P/`: saved Board (7), Research results (2) and build-limit click (2), linked Step, send-back, approved merge, offscreen pull poll, gate Stuck, deferred receipts (including non-replay of historical notices), core Graph (29), core/CLI Jev (13/16), usage-limit CLI, terminal pull and owner-step refusal, board settings, automatic migration (3), core contract (5), core stalled (3), and standalone Connect (42) passed. `r5-clippy-split.log` records workspace Clippy with `-D warnings` passing before committing the split head. `docket check --json` and commit hooks used the copied registry, not the live projects. Both proofs passed at the prior checkpoint; they need a final-head run. The focused `wake::` run before the split was **78 passed, 118 failed**, dominated by obsolete fixture paths and deleted controls.

The first Round 4 runner's core and CLI baselines at `476a2588` failed (`r4-full-docket-{core,cli}.log`). Its window run overlapped source edits and is not a behavioral result; `r4-window.log` remains the earlier full behavioral baseline. The coordinator-approved split runner at PID `3829311` runs full core then CLI, writing `r5-split-full-docket-{core,cli}.{log,exit}`. Wait for the runner before another heavy command. Still open: delete remaining old Go/Triage write paths and `board_active()` guards and reduce the hold code to read-only migration; port core/CLI fixtures and coordinate deleted test APIs with the window builders. The Graph `saved_columns_view` exception remains. No push or install.

## Earlier continuation at `476a2588`

**Not ready to install.** Same feature branch, clean worktree, main through #716. The earlier handover was premature (the provider's token count is not the footer's context percentage). The continuation checked the actual footer with `hc read "$HC_TERMINAL_ID"` near the 80% limit.

- `a2043669`: deleted window Work approvals and Backlog renderers, controls and navigation states. The old session strings still reopen on Questions/Board. Review desk keeps Questions, Steps, messages and pull approval; its wire Backlog field now reads saved cards, and the retired Go count is empty. Kept coordinator selection with the existing connection controls. Removed the local-only defect preview that had no caller outside Work approvals; separate question/pull viewers remain. Added a semantic test target for the Board project picker; shared click helpers now open that picker for All projects and use the live Review desk without an old overflow tab. No Graph restyle.
- `076babea`: ported the common slot fixture from `ready --go` / pickup strings to `ready --json`, actual capacity/slot results, saved board transitions and migration. All **130** slot tests passed. Collision waits retain the exact typed verdict, blocker/paths and journal replay checks. A real pull still migrates only its named card into Review, not other ticket files carried by the pull. Design pick, finishing, self-build, rescheduling and Stop tests remain.
- `c06e7a68`: removed core First and ticket-pause stores and their retired command tests. Kept slot lifecycle pauses and Stop behavior. Normal writes no longer reconcile legacy approval, cascade parking, or remove old marks when closing. A binary regression first failed when closing a saved card deleted its old mark; it passes with the card in Done and the mark byte-for-byte intact. Removed public CLI `check --clean-go` and `--clean-closed`; `docket check [--all]` validates without cleaning migration inputs. Removed obsolete hold retirement calls from pull confirmation/send-back; exact pull/merge decisions were not changed. Column writes now reject grouping cards consistently.
- `476a2588`: removed the project-parking mutator, its cutover check and tests that clicked retired parking controls. Production capacity settings no longer look for parked projects; all configured projects retain their guarantee eligibility. `legacy_parking_does_not_move_a_project_slot_into_shared` passed.

**Still open, in order:**

1. Core still compiles old `pickup.rs`, `repository/store/holds.rs` mutation helpers, triage/Go write helpers, and the old `board_active()` guards in `repository.rs`, `repository/store.rs` and `repository/write/triage.rs`. Keep the exact migration codec and synthetic step import; do not delete or modify historical records. `repository/write.rs::write_record` is now the active writer; the old `write_locked` exists only for retired triage. That separation makes deleting the old write chain possible without losing dependency checks or atomic publication. `crates/docket-window/src/go.rs` is now only the passive `pickup`/`slots` projection, not Work approvals. The remaining live dependencies are the never-populated old window `Model.queue` / `collect_ready`, the control wire pickup/stalled summaries, and old hold reads in `model`, `steps` and `pulls`. Use the saved columns, current slot line and `display_state::diagnostics` instead. Keep pending send-back, exact-approval and answer receipts when deleting old Ready/Go notice replay; `wake.rs` also handles those. Graph's `saved_columns_view` is still a named exception. The search is not clean.
2. Finish porting core, CLI and window fixtures. Main hints: `r4-window.log` is the first actual full window run after removing handlers and updating shared clicks: **608 passed, 489 failed** at that snapshot. The most frequent remaining painted misses were retired `desk queue Go approvals`, `Approve`, `Backlog tab` and `Triage`, plus active paths still looking for old topbar/rail names (`beta`, `Divider`, `Set limit for all projects`, `Tickets`, `Research results`). Port the latter rather than deleting them. Cases that use `wake::approve_epic` and `approved_work`/ledger fixtures still attempt Go writes before reaching what they test. Use board moves for active setup and remove only tests of retired controls. Preserve tests of pull approvals, questions, Steps, Stop, collisions and lifecycle. The dedicated `saved_board` test suite passed all 7 at both widths/scopes. Do not use the `r3-full-docket-cli/window` logs as behavioral baselines: those ran while files were being edited and hit compile/doc errors. The core baseline in `r3-full-docket-core.log` reached six targets, including the legacy Go/hold/stalled contracts.
3. The tree has not met the full-suite or `rg` gate. The final head needs both proof scripts and fresh suites. Do not install or push based on focused successes.

### Continuation checks

Scratch logs are in `/var/tmp/docket-uba.7.w0Ft8P/`. Build commands use `nice -n 19`, four jobs and private XDG homes.

| Command | Result |
| --- | --- |
| Round 3 runner: `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`, then the corresponding `verify-collisions` script | Both exit 0 at `824380e6` (`r3-proof-*.log` / `.exit`). The previous Connect run also exited 0. |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test slots`; `cargo test -j 4 --locked -p docket-window --lib input_tests::saved_board` | 130 and 7 passed after the window slice (`r4-window-slice-r2.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test ticket_state closing_a_board_card` | Red: card closed but mark missing (`r4-close-red.log`). Green: card Done and old file unchanged (`r4-close-green.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test connect` | 42 passed after the pure writer change, before the final parking removal (`r4-connect.log`). |
| Workspace Clippy with `--all-targets --all-features --locked -- -D warnings`; no-desktop CLI `--test help --test contract --bin docket`; `--test ticket_state closing_a_board_card`; `--test slots` | Clippy exit 0 and 59 + 10 + 12 + 1 + 130 tests passed after the core cleanup (`r4-core-clean-focus-r2.log`). Workspace Clippy and `--test slots legacy_parking` also passed at `476a2588` (`r4-parking.log`). |
| `cargo fmt --all`, `git diff --check`, normal commit hooks using copied projects | Passed. No scratch window opened this continuation. No install or push. |

Sequential runner PID `686774` is checking the committed head: `cargo test -j 4 --locked --no-fail-fast -p` for core, CLI and window, standalone no-default-features `--test connect`, then both proof scripts with `timeout 900`. Read `r4-full-*.exit`, `r4-connect-final.exit` and `r4-proof-*.exit` plus corresponding logs. Do not start another heavy build until it exits, and avoid editing source while it is compiling if you need a reliable head baseline. The writer and slot-focused tests above finished before this runner started.

## Historical Round 3 checkpoint at `824380e6`

**Not ready to install.** Worktree clean on `feat/docket-uba.7-board-only`; main through #716 is still merged. No push, install, owner window, or real project ticket edits. The two decisions in Round 3 are implemented; the rest is not green.

- `7b8d254b`: reproduced stale redemption with the real CLI (`r3-grant-red.log`): after Ready → Backlog → Ready with no poll, the old ID returned exit 0 and `launching`. A new grant now stores the timestamp of the saved scheduling move, independently of the collision admission pin. The reader checks saved columns again under the machine lock and revokes unused start grants with a missing or different scheduling revision before reuse or redemption. Already redeemed launches and consumed Foreman offers keep their reservations. The original redemption test is green. A second binary test covers polling after the same round trip with collision enforcement off; both tests are part of `verify-slots`.
- That commit also pins the owner's map decision: a Ready `wayfinder:task` gets a `new` grant, the `wayfinder:map` grouping ticket is not on the board and never enters the wait journal.
- `6e9674e3`: remove the last CLI `board_active()` checks and the legacy rank-input adapter. The real rank still uses filing day and priority; the Go/inheritance/First fixture was replaced, while the low-level lending replay tests remain. `824380e6` removes normal-load reads of old Go, holds, First, pauses and parked epic groups, and removes stale Go/claim advice from `check`. The migration alone loads the legacy admission and hold records before importing synthetic owner steps; the repo build limit still loads normally. The last commit also fixes Clippy in the new rank fixture.

### What is still open

1. Delete the retired Work approvals and Backlog handlers. `crates/docket-window/src/go.rs`, `go/` and `backlog.rs` still compile. Trace `view/needs_you.rs`, `view/needs_you/chrome.rs`, `view/panes.rs` and `navigation.rs` as well as direct callers. Do not remove pull approval or Needs you. Only legacy local defect preview still constructs `Viewer::defect`; active question/pull viewers are separate. The receipt row is already in `view/messages/undo.rs` and the slot poll is already separate. The `pickup_by_repo`/`stalled` wire fields still call old `go/pickup.rs`; `display_state/diagnostics.rs` and the saved slot line provide the active board diagnostics. Preserve the `backlog` wire field with saved Backlog cards, not old parked groups. Do not change Graph rendering (`saved_columns_view` belongs to docket-uba.9).
2. Remove remaining core `board_active()` branches in `repository.rs` (`ready_go`), `repository/columns.rs`, `repository/store.rs`, and `repository/write/triage.rs`, along with their retired callers. `repository/columns/cutover.rs` still declares it; two old assertions in CLI `ticket_state` still use it. The old `pickup.rs`, old account paths in `stalled.rs`, and hold mutations remain. Preserve the decoder and exact owner-step migration, and do not rewrite the legacy store. `docket check --clean-go`/`--clean-closed` are still exposed as legacy repairs; audit their callers when removing old mutations.
3. Port the red suites rather than making obsolete routes work. In CLI `slots.rs`, most remaining failures start at the common `ready_row` helper (`ready --go --json`); assert real `capacity --json` / `slot` results and saved cards at each call site. Do not simulate old pickup strings in the test adapter. Keep collision, exact-approval, Stop, and launch assertions. Window tests also need the shared real click helpers updated: the previous failure log's most common missing targets were `Project picker`, `›`, and `Open Review desk` routes, not all Questions lookups. Some old tests cover only deleted controls; mixed tests (e.g. question editor plus Backlog editor) need to keep their active half. The search is not clean. No failure was waived.

### Round 3 verification

All commands used private XDG homes and the scratch target under `/var/tmp/docket-uba.7.w0Ft8P/`. Heavy commands ran sequentially with `nice -n 19` and four jobs.

| Command | Result |
| --- | --- |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test slots rescheduling_does_not_restore` | Red at `7e968a13`: stale ID redeemed (`r3-grant-red.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test slots reschedul` and the same with `ready_map_task` | Green: 3 and 1 (`r3-grant-green.log`, `r3-map.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test connect` | 42 passed after the grant fix and again after CLI cleanup (`r3-connect-pin.log`, `r3-connect-branch.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test ticket_state` with each of `automatic_board_move`, `migration`, `all_projects_saves_columns`; `cargo test -j 4 --locked -p docket-core --test slot_inputs --test slots_replay` | 2 + 2 + 1 + 1 + 2 passed at the final round source (`r3-load-focused.log`). Includes exact Stop and imported owner step. |
| `CARGO_BUILD_WARNINGS=deny cargo clippy -j 4 --workspace --all-targets --all-features --locked -- -D warnings` | Exit 0 on final round source (`r3-clippy-load-r3.log`); earlier lint errors in the test fixture were corrected. |
| `cargo fmt --all`, `git diff --check`, and normal commit hooks with the copied project registry | Passed. `docket check --json` also exited 0 (`r3-check.log`). |

The sequential verification runner at PID `2391521` uses only the scratch data homes and the shared scratch Cargo target. `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` exited 0: six models, four binary lock tests, and three rescheduling tests. The runner is now on `verify-collisions.sh`, followed by `cargo test -j 4 --locked --no-fail-fast -p` for core, CLI and window, then standalone no-default-features `--test connect`. Read the `r3-proof-*.exit`, `r3-full-*.exit`, `r3-connect-final.exit` and corresponding logs for results; do not start a parallel heavy build or interpret an in-flight check as passing. The first proof invocation with a fresh XDG home started installing unrelated mise tools and was stopped, then restarted using the existing mise tool cache and `MISE_AUTO_INSTALL=0`. The full gate still needs a green final head.

## Previous round — not ready to install

- Stop resume now clears the saved card only when it still waits on that exact binding Stop. A second completion is a no-op. A Foreman run still occupies its slot until `Finish`; this is covered separately from self-slot release and requeue.
- Graph captions read saved cards even in the fallback renderer. Removed the window Triage page, First and pause handlers, the old core Triage reader and `ticket_state.rs`. Slot polling, undo rows, the viewer target, and Graph decoration were moved next to their active callers.
- Removed Graph’s focused **This epic · Approve N** and **All epics · Approve N**, its map **Approve N** (and the old unmarked-work summary), the hover/keyboard approval preview and **Undo** receipt, and the map/focus **Close epic** confirmation and undo. There is no atomic multi-card Board move equivalent to batch Go, and a grouping epic has no Board card to close. No control was retargeted, and the Graph toolbar, map grid, camera, and open-build shortcut were not redesigned.
- Graph evidence, from the same fictional Harbor/Garden setup with a focusable ferry epic and a finished ramp epic: [972×595 focus before](evidence/before-972x595-graph-focus.png) / [after](evidence/after-972x595-graph-focus.png), [map before](evidence/before-972x595-graph-map.png) / [after](evidence/after-972x595-graph-map.png); [1642×685 focus before](evidence/before-1642x685-graph-focus.png) / [after](evidence/after-1642x685-graph-focus.png), [map before](evidence/before-1642x685-graph-map.png) / [after](evidence/after-1642x685-graph-map.png). Captured with the normal CLI/window builds in a private headless compositor, which was closed. No owner window was driven.
- `origin/main` at `3f7a93e0` (#715 and #716) merged in `a540d861`. Retained the required-command refusal for absent/empty `after_merge` and the exact `missing:` line. The test checks that refusal leaves the saved Review card untouched, a close-out wait stays Blocked on reread, and reporting the configured command at the approved head closes to Done.
- `7140b387` removes the separate Backlog body, its epic restore/undo code, and the reader’s internal Go/Ungo writes. Old Backlog and Triage sessions reopen on Board. Old Go sessions reopen on Questions. Neither the Review desk’s history nor its queue selector opens Work approvals.
- `819331b3` ports rank fixtures rather than changing expected grants. The two finishing-overlap cases now use Ready → In progress → Review; the rebuild cases explicitly reschedule with Backlog → Ready after the abandoned or retired attempt. The original grants are unchanged in all of those tests. The reported-design rejection still failed with an actual Review → Backlog → Ready path: before the fix capacity read one free slot and no grant; the test expected that ticket’s `design_round` grant. The rank adapter now recognizes the rejected pick as the end of the prior round, as the old adapter did. The test passes with its original expected grant.
- `7e968a13` ports three older pause tests to saved Card moves. A poll while the card is in Backlog returns its unused grant. A separate wait on an active worker does not release that worker’s slot. Redemption while a card remains in Backlog is refused even with no capacity poll in between. The test for moving the card back to Ready before that poll exposed the stale-grant regression below.

### Checks from this round

Commands below used scratch XDG homes, the existing scratch Cargo target, `nice -n 19` and four build jobs. Logs are in `/var/tmp/docket-uba.7.w0Ft8P/`.

| Command | Result |
| --- | --- |
| `cargo test -j 4 --locked -p docket-core --test instruction a_completed_resume` | Red before the change: Resume recorded Done but did not clear the saved wait (`round-resume-red.log`). |
| `cargo test -j 4 --locked -p docket-core --test instruction` | 11 passed (`round-instruction.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test connect` | 42 passed after the merge and 42 passed on the final rerun (`round-merged-connect.log`, `round-final-connect.log`). |
| `cargo test -j 4 --locked -p docket-window --lib input_tests::saved_board -- --test-threads=1` | 7 passed, including both widths and scopes (`round-clean-saved-board-r2.log`). |
| `cargo test -j 4 --locked -p docket-window --lib graph::tests` and `cargo test -j 4 --locked -p docket-window --lib navigation::tests` | 9 and 2 passed (`round-graph-tests.log`, `round-final-navigation.log`). |
| `cargo test -j 4 --locked --no-fail-fast -p docket-core`, then `-p docket-cli`, then `-p docket-window` after the merge | **Red.** Core: 665 passed, 52 failed in six targets. CLI: 502 passed, 189 failed in 24 targets at that run. Window: 529 passed, 574 failed. These runs predate the later focused fixture ports (`round-merged-docket-*.log`). |
| `cargo test -j 4 --locked -p docket-cli --no-default-features --test slots --test receipt --test review --test help --test guard --test discovery --test documents --no-fail-fast` | Help 12/12, guard 2/2, discovery 4/4, documents 24/24, receipts 75/75, review 7/7 (across `round-ported-cli-r2.log` and `round-grant-regression.log`). Latest `slots` rerun: **104 passed, 25 failed** (`round-slot-ready-replay.log`). |
| `CARGO_BUILD_WARNINGS=deny cargo clippy -j 4 --workspace --all-targets --all-features --locked -- -D warnings` | Exit 0 (`round-commit-clippy.log`). No lint floor changes. |
| `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` | Exit 0: six capacity models and four binary lock tests (`round-final-proof-slots.log`). |
| `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` | Exit 0: all 15 cases (`round-final-proof-collisions.log`). Neither model covers a saved Ready → Backlog → Ready move between polls. |
| `cargo fmt --all`, `git diff --check`, `docket check --json` and normal commit hooks | Passed. `docket check` used the copied project registry. |
| `cargo build -j 4 --locked -p docket-cli` and the private `capture-graph.sh` | Built and captured all eight Graph pictures. Verified dimensions with `file`; no scratch window remained. |

### Still open at the end of the previous round

Use the Round 3 checklist above for current status. The notes below record the earlier diagnosis.

- **Do not install.** The old-flow search is not clean. Core still has `board_active()` branches as well as legacy reads and hold handling in `docket-core/src/pickup.rs`. `crates/docket-window/src/go.rs` and parts of `backlog.rs` still compile the old Work approvals handlers behind internal navigation, even though the normal window no longer opens that page. The Graph-only `saved_columns_view` display branches remain. The automatic migration still uses the old hold codec; do not strip that decoder or rewrite the old records.
- The full suites are not green. Core failures still include old Go write fixtures, legacy hold tests and the old rank/pickup contract. CLI still has unported setup around obsolete `--go`, pause, hold and project parking flags. Window tests still use old queue routes as well as obsolete Home and Work approvals fixtures. No failures were waived.
- **Confirmed capacity regression:** `rescheduling_does_not_restore_the_grant_taken_back_by_putting_aside`. Reproduce with `nice -n 19 cargo test -j 4 --locked -p docket-cli --no-default-features --test slots rescheduling_does_not_restore`. On the old pause → resume path, redeeming the original grant fails and the next grant has a different ID. After explicit Ready → Backlog → Ready with no polling in between, the same redeem returns success and `launching` with the old ID. A read while Backlog does reject it. Recommendation: pin a board scheduling revision to unused start grants and revalidate it under the machine lock before reuse or redemption. Keep the regression red until that works. No worker was launched.
- One slot case still needs a policy read: `map_work_is_never_ranked_or_counted`. Its old `wayfinder:task` fixture records no grant; an explicitly Ready `wayfinder:task` now gets one `new` grant. `wayfinder:task` is not the `wayfinder:map` grouping card excluded by `on_board`. Confirm whether a Ready map-owned task should remain ineligible or whether this is now an ordinary scheduled task. Do not change the expected grant without settling that distinction. The two finishing-overlap and rebuild cases that prompted the earlier question no longer differ.
- Try only in a scratch checkout: open Board at 972×595, switch to All projects, and use the existing Graph focus and map; neither offers batch approval or close-epic. In an isolated Connect fixture, stop and complete Resume; the next card still cannot take the Foreman run’s slot until Finish. No push or installation was attempted.

### Resume here (historical handover from 4927d592)

The cleanup remains open. Do not install, push, or mark the ticket done. The last integrated main is `746ef25b` (#713), merge `d2643c6e`. The coordinator asked to merge `origin/main` including `c7df5355` (#715) **after** the remaining cleanup; the fetched remote has since advanced to `3f7a93e0`. Preserve #715’s missing-command refusals and exact-head checks alongside the saved Review handoff; rerun `--test connect` and the window suite after that merge. Handover head: `4927d592`; worktree clean.

1. The shared production inputs to admission now live in `crates/docket-cli/src/slots/evidence.rs`: questions/design waits, real Steps, and fresh terminals. Keep the fork between observed slot facts and persisted claim/lifecycle evidence; do not restore `active_holds` during rank. `docket stalled` uses saved columns and live diagnostics. The CLI `ticket_state.rs` projection and `parked_hold.rs` are deleted; `docket ticket-state` is a passive `board_report.rs` compatibility read. These are in `9d4e234d`.
2. The window uses column-native captions and a separate Stuck diagnostic in `display_state/diagnostics.rs`, and saved columns for epic-child progress (`4927d592`). In List/reader the diagnostic is not the card status. The old Go/pause actions in the reader and legacy List heading/filter branches are gone. `rg -n 'saved_columns_view\(' crates/docket-window/src` now hits only `graph.rs`, `graph/map.rs`, `graph/breadcrumb.rs`, and `control.rs`. Keep that Graph exception until docket-uba.9; do not alter its layout. `84f4269c` drops Foreman's remaining legacy Go claim fallback and uses the shared binding-instruction reader for Stop.
3. Remaining: remove the internal Triage/Backlog/Go/First/pause handlers and core `pickup.rs` / `ticket_state.rs`. Do not delete shared pieces still called elsewhere: window `go::slots` (slot poll API), `go::receipts::row` (messages and Graph), `go::pictures::Target` (viewer), `go::approval_error` (Board move errors), and `go::wording` (Graph decoration) need to live beside their active owners. The core Hold codec is still required for one-time migration. `instruction::release_resumed` still releases an old hold; port that path before deleting legacy mutation APIs and keep Foreman occupied until Finish. The core ticket-state projection is still used by Graph's fallback and the retired Triage page. Switch Graph reads to saved cards without restyling, then remove the Triage reader and projection together. The old-flow search is **not clean** overall.
4. Full runs (sequential, low priority; scratch root `/var/tmp/docket-uba.7.w0Ft8P/`) produced `board-only-clippy-final.log` and `board-only-docket-{core,cli,window}.log`. Clippy exited 0 before the last small Foreman/GUI test edits; rerun on final head. Core failed seven targets, including obsolete project-parking and v4 pickup declaration assertions, and `tests/go.rs` fixtures exercising legacy writes after automatic cutover. CLI failed 24 targets; many fixtures still call retired `go`, `hold`, `park-unmarked`, or `column preview`. Connect ran in that CLI suite and passed 41/41. The window suite finished with 422 passed and 712 failed. The new caption and Stuck tests passed. Many failures start at `input_tests.rs:152` because fixtures still look for the old Questions/Decisions tabs instead of opening Needs you. Port the shared fixture navigation first to distinguish remaining regressions from stale UI paths. All three suite runs exited 101; the runner is no longer active. Do not paper over failures by making Go live again or lowering the lint floor. Preserve approval, Stop, migration, slot and lifecycle coverage when porting fixtures; remove assertions for deleted controls. Recheck log tails before quoting totals, and rerun Connect independently on the #715 merge.

The branch is based on `origin/main` at `56536123` (#709). Nothing was pushed or installed. No registered project or live window was edited.

- `aadc6789`: first-load migration, Board Home in both scopes, no owner switch or environment setting, and decision bookmarks excluded from scheduling and slots. This is the base supplied to docket-uba.9.
- `91c8cb0a`: copy an open synthetic owner step into the shared Steps store at the same ID, without notifying anyone. The card waits in Blocked. Questions and Steps use the saved wait target for one-ask dedup.
- `e9b0dc0f`: retire the old CLI steering commands and window sends; declare consumer contract v5.
- `cc5a6f8a`: rank slots from columns only; stop reading project parking from config and remove its picker controls. Remove the Triage, Backlog and Work approvals tabs from the ticket/decision chrome.
- `38deb63b`: lint fixes and upgrade guidance.
- `45d1f752`: watch individual saved column records for slot-window cache invalidation. Port the useful slot-window tests to real board moves and remove two tests for the retired v4 Ready serializer. v5 Ready fields are checked through the CLI contract test.
- `6311587e`: list the board commands in CLI help and explain automatic migration.
- `41f96d93`: read Foreman waits and owner Stops from saved board state; keep merged cards in Review for required close-out.
- `36442cdd`: restore the approved Needs you control, align priority with the ticket ID and suppress empty-column scroll cues.
- `86469884`: migrate exact hold reasons and targets as card history, independent of card placement; don't treat a terminal for a retired loop as a running worker.
- `0684de2d`: remove the legacy Home renderer; put live Board evidence in `docket_core::board_evidence` and rank presentation in `docket_core::slots::line`. Board cards no longer call the legacy ticket-state projection. The migrated wait is visible on the card tooltip.
- `1cdef1ed`: delete retired CLI steering handlers and retain the active-Foreman wait-clear refusal.
- `97d4a637`: import binding Stop waits into Blocked at the same instruction ID, source slot stops from the saved target and fresh terminal observation, and keep active Foreman runs occupied through Finish.
- `a18fe764`: merge `origin/main` at `363dadd8` and port #710’s three fixture setups (four cases) from Go to `schedule_card`. All 31 connection tests passed.
- `76a32701`, `c36c078b`: the capacity report reads saved Ready cards and the current snapshot rather than legacy pickup diagnostics. The allocator was not changed by this reporting port.
- `16a18ef2`, `a65f8afd`: pin the existing List/detail Review captions and Stuck chip, then source the Review captions from saved Review plus live pull, terminal, gate and release evidence. The List and ticket reader take their labels from saved columns.
- `d2643c6e`: merge `746ef25b` (#713). Preserve exact-head and reported-command checks and keep unfinished close-out in saved Review without a legacy hold. The two refusal tests assert that the ticket stays open and its saved card is unchanged. All 41 connect tests passed (`merged-746ef25b-connect-r2.log`).

**Still open:** `docket-core/src/pickup.rs`, both `ticket_state.rs` projections, and the internal Triage/Backlog/Go/First/pause handlers still have callers. `docket stalled` still uses the CLI projection and reads legacy holds; slot admission still reads shared design/terminal facts from the module that hosts legacy pickup. The Stuck chip and non-Review captions still use the window projection; the caption test guards the Stuck chip but does not port its reader. List/detail epic-child progress still has legacy status calls. `rg` is not clean. Graph still calls `saved_columns_view()` in its renderer, map and breadcrumbs and sets `graph.saved_columns` in `control.rs`; there are also non-Graph callers in the desk, ask chrome, and List/drawer controls. No graph restyling was done. This is not ready to install.

## Registered copies

Opened All projects on scratch copies of the eight roots from the real config. Used a passive Herdr read and the forge from the scratch checkouts. Reloaded each project and compared the saved migration record byte-for-byte. The initial record is `tickets/.board-cutover.json`; no Markdown ticket was rewritten by the migration. The `docket-uba.8.md` addition in the scratch diff is the fixture copied after #709, not a migration edit. Closed cards stayed Done. Counts exclude epics and planning maps, which group cards rather than getting cards.

| Project | Backlog | Ready | In progress | Review | Blocked | Done | Old Go read |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| dotfiles | 2 | 0 | 0 | 0 | 0 | 224 | 0 |
| skills | 7 | 0 | 0 | 0 | 0 | 521 | 5 |
| docket | 6 | 0 | 1 | 0 | 0 | 731 | 6 |
| form-engine | 19 | 0 | 0 | 3 | 0 | 124 | 17 |
| we_go_next_dev | 4 | 0 | 0 | 1 | 1 | 112 | 2 |
| gw2 | 7 | 0 | 0 | 0 | 0 | 1 | 0 |
| wow-addons | 2 | 0 | 0 | 0 | 0 | 8 | 0 |
| foreman | 1 | 0 | 0 | 1 | 0 | 129 | 2 |

All eight returned an empty Ready list. `docket-nwi.70`, `docket-nwi.71` and `docket-uba.8` are in Backlog. Decision cards cannot schedule or take a slot even if an older client saved a Ready record. The scheduling actor rule is `docket_core::column::permits_actor` (owner-only for `Schedule` / `ScheduleBlocked`).

The one imported owner step was `we-s-hold-we-j3l-1797219019859198577` for `we_go_next_dev` / `we-j3l`. Its instruction, `then`, ticket, asker, timestamp, ID and Open state matched the copy's legacy data. The saved card is Blocked on that exact ID. A second load creates no additional copy; no notification is sent by import. No real owner step was changed.

Uncertain or retired open work left in Backlog:

| Project | Ticket | Observation |
| --- | --- | --- |
| docket | `docket-e8q` | No live worker, open PR or confirmed handoff |
| form-engine | `fe-813.11` | No live worker, open PR or confirmed handoff |
| form-engine | `fe-tme.9` | Retired build; ticket still open |
| wow-addons | `wa-tlg.3` | No live worker, open PR or confirmed handoff |
| foreman | `fm-2hj` | Retired build; ticket still open |

The coordinators for `fe-tme.9` and `fm-2hj` can check remaining close-out work; neither moved to Done by inference. The latest rerun saw a current PR for `fm-2hj` ([foreman#60](https://github.com/rpmessner/foreman/pull/60)), so the scratch card is Review instead of Backlog, with no Ready entry. `git diff --exit-code -- tickets/fm-2hj.md` confirmed the notes and acting instruction `f93afdd18582` were unchanged.

The second live rerun compared the exact `(reason, waits_on)` from all 28 legacy hold files against the saved `previous_waits`: docket 4, Foreman 2, form-engine 16, skills 5, we_go_next_dev 1, and zero each in dotfiles, gw2 and wow-addons. **No reason or target was lost.** The `fm-2hj` wait still says `rescope`; the reason is “Second trial stopped as broken; waits for the owner to read the trial record and say what to fix before a third.” The `we-j3l` saved history is separate from its live imported Step, which remains the card's active wait. The verified seeds are under `/var/tmp/docket-uba.7.w0Ft8P/holds-evidence.WfIlRL/`.

## Pictures

All 19 PR pairs are in [evidence/](evidence/). The heading crop is linked in this report only. Before is `3f7a93e0`; after is `c70936fe`. Both normal builds used identical fictional Harbor and Garden repos and one private headless compositor, now closed. The former Triage pictures show the old tab position and the corresponding Board header. File dimensions were checked against every requested size.

- 972×595: [project before](evidence/before-972x595-project-home.png), [project after](evidence/after-972x595-project-home.png), [All before](evidence/before-972x595-all-projects-home.png), [All after](evidence/after-972x595-all-projects-home.png), [Triage before](evidence/before-972x595-former-triage.png), [position after](evidence/after-972x595-former-triage.png).
- 1642×685: [project before](evidence/before-1642x685-project-home.png), [project after](evidence/after-1642x685-project-home.png), [All before](evidence/before-1642x685-all-projects-home.png), [All after](evidence/after-1642x685-all-projects-home.png), [Triage before](evidence/before-1642x685-former-triage.png), [position after](evidence/after-1642x685-former-triage.png).

Both builds file the same sample confirmation for the one-ask view. The new Board shows **Needs you** with no open asks and **1 needs you** after filing it. The old Home badge also counts work approvals.

| Size and scope | Zero asks | One ask |
| --- | --- | --- |
| 972×595 project | [Before](evidence/before-972x595-project-zero-asks.png) / [After](evidence/after-972x595-project-zero-asks.png) | [Before](evidence/before-972x595-project-one-ask.png) / [After](evidence/after-972x595-project-one-ask.png) |
| 972×595 All projects | [Before](evidence/before-972x595-all-projects-zero-asks.png) / [After](evidence/after-972x595-all-projects-zero-asks.png) | [Before](evidence/before-972x595-all-projects-one-ask.png) / [After](evidence/after-972x595-all-projects-one-ask.png) |
| 1642×685 project | [Before](evidence/before-1642x685-project-zero-asks.png) / [After](evidence/after-1642x685-project-zero-asks.png) | [Before](evidence/before-1642x685-project-one-ask.png) / [After](evidence/after-1642x685-project-one-ask.png) |
| 1642×685 All projects | [Before](evidence/before-1642x685-all-projects-zero-asks.png) / [After](evidence/after-1642x685-all-projects-zero-asks.png) | [Before](evidence/before-1642x685-all-projects-one-ask.png) / [After](evidence/after-1642x685-all-projects-one-ask.png) |

## Consumer handoff

**Version 4 → 5.** Dotfiles must ship its matching guard declaration before installation. Tested `docket contract --json` and compared `docket guard paths --json` against `73bc4818` in the same scratch environment.

- `guard_paths_keys`, old and new: `checkout`, `config`, `data`, `data_root`, `git_common`, `owner_commands`, `owner_flags`, `owner_ui_send`, `projects`, `projects_local`, `settings`.
- No path was added, removed or renamed. In particular, `git_common` still protects `docket/go` and `docket/hold`. They are legacy migration inputs, not a fallback workflow.
- `owner_ui_send`: `[answer, go, ungo]` → `[answer]`. `owner_commands` removes `column switch`, `first`, `go`, `park`, `pause`, `resume`, `triage`, `unpark` and adds none. `hold --list` is gone in v5; a v4 compatibility fallback may still recognize it for the older CLI.
- The old reader rejects the migration file if it contains `uncertain` or `previous_waits`. Restore the prior Git record before rolling back; do not run a mixed-version launch or cutover.

| Stop using | Use instead |
| --- | --- |
| `docket ready --go [--unclaimed]`, `ready --unmarked`, `pickup` / `go_from` / `pause` as launch signals | `docket ready --json [--scope …]` for the column; `docket capacity --json` and `docket slot redeem` for a live grant. Read Backlog in the board. |
| `docket go [--clear]`, `go --migrate`, `docket ui send go/ungo ID` | Owner moves the card between Backlog and Ready. There is no inherited or chat-granted authorization. The load migrates old records without a command. |
| `docket new --owner-request` as a grant, `docket update --status in_progress` as a start | New work starts in Backlog. Keep the request as provenance or a note. Use the slot protocol to observe actual pickup. |
| `docket pause`, `resume`, `first` | Move aside to Backlog and reschedule on the board; use a recorded blocker for a real wait. Slot priority uses the saved card, project order and continuation. |
| `docket hold`, `hold --list`, `release` | `docket column wait TICKET --reason TEXT [--waits-on ID]`, see Blocked, and `docket column clear TICKET` after checking the trigger. Use `step create` for owner actions and `pull show` for a pending pull; do not make a second ask. Legacy condition/timer/parked-project holds have no separate control. |
| `docket park`, `unpark`, `park-unmarked`, `parked` as a routing status | No project parking. Unschedule individual work on the board. Existing old parking entries are ignored. |
| `docket triage` (all actions and list modes), `docket ui send triage/backlog` | `docket ui send home` (`board`), open the Backlog column, or use `docket ls --ages` for age facts. Close with a reason; there is no bulk inherited approval. |
| `docket column preview`, `docket column switch` | No command. Inspect and commit the first-load migration record. |

Skills/dispatch, Foreman and form-engine should update callers before installation; dotfiles should update its command inventory, fallback and declaration. No external repo was edited. Exact-head merge commands, owner question responses and ordinary step commands keep their contracts.

## Capacity parity for saved Stops

Ran `capacity --json` on eight separate project copies per phase, with the same pinned Herdr observations, cached read-only forge evidence, limit 15 and empty private capacity journals. The old board adapter (`docket-holds`) and new saved-Stop adapter (`docket-binding-stops`) both saw `docket-uba.7` occupying one slot, no grants or launches, and 14 free slots across every project. The compared fields had no differences. The legacy v4 run saw the same occupied slot but granted `docket-uba.8` from its Go mark (13 free); that card intentionally starts in Backlog after cutover. v4 also listed five historical skills waits as paused (`sk-04s.17`, `sk-04s.18`, `sk-0kq.10`, `sk-0kq.5`, `sk-0kq.6`). These reference ordinary, completed instructions on `sk-biw`, not binding Stops on those cards; their reason and target remain in history without an active slot stop. The full files and comparison are in `/var/tmp/docket-uba.7.w0Ft8P/capacity-parity-saae4t3f/`.

The new slot regression occupies a self slot, then records a binding card Stop. It failed before the port because the self slot stayed occupied. Now the stop releases it and grants the next card; completing and clearing the stop reclassifies the first as Resume without replacing the next card's grant ID. The migration regression went red (Backlog instead of Blocked) and green with the exact instruction target retained and Markdown unchanged. The existing Foreman Stop replay/Finish regression also passed (`binding-stop-focused.log`).

## Verification

Logs and throwaway harnesses: `/var/tmp/docket-uba.7.w0Ft8P/`.

- `nice -n 19 cargo test -j 4 --locked -p docket-cli --test ticket_state automatic_board_move -- --test-threads=1` and the same command with `all_projects_saves_columns`: RED on the base (open PR was Backlog, no saved record, no records in All); GREEN, 2 + 1 tests. Retired-open loop case independently RED (Review instead of Backlog) before GREEN.
- Same CLI test command with `decision_bookmarks`: RED (could schedule a decision); GREEN (Backlog despite Go, schedule refused, no grant even with an older saved Ready move).
- Same with `migration_keeps_an_open_owner_step`: RED (Backlog with no real step); GREEN (Blocked on the same ID and data, single real copy, `Steps` and `Questions` reject a different one-ask request, owner can complete it).
- `nice -n 19 cargo test --locked -p docket-core --lib ask::tests`: 11 passed.
- `nice -n 19 cargo test --locked -p docket-window --lib input_tests::saved_board -- --test-threads=1`: 7 passed, including both widths and both scopes.
- `nice -n 19 cargo test --locked -p docket-cli --test contract`: 10 passed. `nice -n 19 cargo test --locked -p docket-core --lib consumer_contract`: 5 passed.
- `nice -n 19 cargo test --locked -p docket-cli --bin docket`: 70 passed. The slot-window regression first failed because an in-place move left the old grant live. It passes both directions: Ready → Backlog leaves the grant, and Backlog → Ready gets a new grant on the next poll. The cache stamps the individual Markdown and JSON files, not just the folder.
- `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`: exit 0 after adapting the binary lock fixture to schedule a card before its handshaking Herdr scan. Six models and four binary tests passed, including the rerun after the cache change.
- `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`: exit 0, 15 model tests on the rerun after the cache change. No proof assertions changed.
- `python3 copy-projects.py`; `LIVE_EVIDENCE=1 AFTER=final python3 check-project-copies.py`: eight copies loaded, each reload kept its file, no Ready work. `cmp` and `jq` verified the real `we-j3l` copy at its migration ID and exact wait target.
- Normal `cargo build --locked -p docket-cli` for both pictures; `bash capture.sh before` and `bash capture.sh after` saved the 12 exact-size PNGs. `hyprctl clients -j` found no Docket PID with this scratch environment after cleanup.
- `docket check --json` via the normal commit hook passed with the scratch registry of dependency checkouts. Earlier attempts using an empty registry or migrated data with a v4 checker refused; no hook was bypassed.
- `scripts/gate.sh` with an empty private `XDG_DATA_HOME` (`gate-6.log`): fmt, workspace Clippy, no-desktop build and all 70 CLI unit tests passed. The gate stopped at `-p docket-cli --test connect`: 3 passed, 24 failed. The failing sessions still call the removed `docket go … --owner` in fixture setup, so the gate did not verify those protected connection, handoff and receipt scenarios. Port the setup to saved Ready moves and the wait assertions to the board; do not drop that coverage. The gate did not reach cargo-deny or the later script checks. Full gate and the old-projection search remain open.
- `cargo test -p docket-cli --no-default-features --locked --test ticket_state automatic_board_move`: 2 passed, including a stale live terminal on a retired loop and the exact migrated wait (`retired-hold-test.log`).
- `LIVE_EVIDENCE=1 AFTER=holds python3 check-project-copies.py`: all eight projects migrated idempotently, zero Ready in every project; 28 exact hold comparisons (`holds-registered-r2.log`). The v4 baseline cannot read the imported Step in the reused `we_go_next_dev` scratch copy; the v5 loads and reload verification passed.
- `cargo test -p docket-window --lib --locked input_tests::home:: -- --test-threads=1` and the same command for `input_tests::saved_board`: 1 + 7 passed (`board-home-port.log`). The retained Home scenario checks All projects epic filtering, handoff to Graph, and return to Board; old lane-only assertions were removed with those lanes. These tests do not stand in for the workspace suite.
- `cargo test -p docket-cli --no-default-features --locked --test connect`: 27 passed before the merge, 31 after (`merged-connect.log`).
- `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` and `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`: exit 0 after the Stop port (6 capacity models and 4 lock tests; 15 collision tests, `verify-instruction-slots.log`).
- `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked`, then the focused capacity unit tests (5), Home/Review diagnostics (3), and saved Board UI (7): passed (`caption-port-final-r3.log`). The Home tests assert identical Review caption text in the rendered List and ticket reader for approval age, waiting for review and tests running. They also verify that the List Stuck chip retains its count through Herdr loss. `cargo test -p docket-core --lib --locked ticket_state`: 19 passed (`caption-port.log`). Full gate remains for the coordinator.
