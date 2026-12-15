# docket-y88 — Inbox

Built on `feat/docket-y88-inbox`. Merged the coordinator’s updated integration tip `289473d` (footer #245, step cards #248, Graph menu #249) without conflicts. Clean worktree, no push, PR, installation or ticket close. No Herdr test terminals or live windows opened.

- `ffd6faae65c3205461eb2b977fb1871552515688` — shared Markdown records, lifecycle, CLI, help and spec.
- `09703f7ea8ed4831c02ac2a3ac3a7993aa0b5a21` — Decisions Inbox, reader, actions, captures and tests.
- `cb692173b3f15ea90dd9fc3ca10839f5b900b4aa` — CLI catalog coverage found missing by the first full gate.

Messages do not add work, holds, Go marks or approval counts. Questions stays the default. `message ls` and `show` do not mark anything read. The window offers Inbox, Saved and Dismissed, quotes the question, renders Markdown and links evidence, and uses the shared Undo receipt. Expiry is on scan, not a background timer.

- `aec35a87b3b7cc618fb759d23e690c71455043fb` — merge integration tip; no further source changes required.

## Evidence

Captured: 289473d5d06b29f04be24cf1aa9b6b5695aa513b aec35a87b3b7cc618fb759d23e690c71455043fb

`builds/docket-y88/evidence/<change>/{before,after}.png` in the main checkout. Native offscreen GPUI, `Request::Shot` with capture motion set, 960 px tall. Same synthetic project with 37 tickets, one question, one step and 30 messages from four agents, five unread and three saved. Retook all eight images. Before uses the window from 289473d with the fixture and message core for seeding only; After uses the merged HEAD with fixed example times in the capture model. Cargo initially reused the baseline test binary from the shared target; cleared the workspace package artifacts and confirmed a fresh build from the merged checkout. All eight evidence files match their new captures byte-for-byte.

| Change | Before | After |
| --- | --- | --- |
| inbox-658 | Questions | Atlas answer, narrow |
| inbox-1198 | List + Questions | List + Atlas answer |
| inbox-saved-658 | Your steps | Rowan answer in Saved, narrow |
| inbox-saved-1198 | List + Your steps | List + Rowan answer in Saved |

### Differences from the four picked tab.png images

- All four inherit the current top bar: narrower Local and project controls, blue selected project label and underline, Projects dropdown in place of the second docket label. The new footer is 12 px taller and shows “Running: unknown · Approved work waits for Herdr” and a separate Set build limit dropdown. This reduces the pane height by 12 px. At 1198 the last visible List row’s second line is partially clipped. It is identical in before and after (compared the bottom 550×80 px of List), outside Inbox. Flagging for the coordinator rather than changing List. The tab labels, counts, list contents, row heights and selection match the pick.
- The filter counts are separate Rail children, giving more space before each count and a slightly wider group. The reader is denser: the heading starts about 2 px higher, the quote 4 px higher and the action row 15 px higher, leaving more space below.
- The shared Markdown renderer uses a square grid with visible rules, equal columns and less inset rather than a shaded rounded table with a tinted header. The code line is light monospace without the decorative terminal glyph instead of teal with a glyph.
- Ticket and disclosure use underlined Rail links. Evidence shows the real reference `docs/specs/docket.md` without a document icon rather than the mock labels Approved work ledger / Draft recovery checks. Mark unread is a small underlined Rail button rather than plain blue text. The Mark unread control is absent from both Saved frames as planned.

### UX critique

Composition: balance and rhythm pass (six equal rows or three saved rows, separated reader, stable action group). Whitespace/recognition: first 658 capture clipped the evidence and disclosure (severity 3); compacted links to 20 px and table/code to 14/20. Final captures show both controls and full action rows. Grouping and control/recovery pass: quoted question distinct from answer; Save and Dismiss differentiated; Undo, Restore and Escape exercised. No further major issue observed. Brand lens skipped (no brand brief).

## Review against 289473d

Rechecked after the merge: 17 focused tests passed, including Decisions strip order, resizing and edge counts, footer traversal, Inbox Tab → arrows → Enter → Escape, step disclosure and checkbox traversal, and the image Retry button (Refresh icon). Footer is a separate tab group. Refresh appears only on failed step images, not in Inbox. No edits needed to the merged Rail kit or step controls.

- **Standards:** fixed Clippy findings, split reader rendering and added missing catalog cases in `docket-cli/src/args/tests.rs`. Core uses `docket_fsm::machine!`, tests compare all 50 pairs to an independent allowlist. Rail controls, shared prose and receipt; no lint exceptions or protected changes. No open Important or Critical finding.
- **Spec:** additional tab moved later tabs behind existing whole-tab edges. Fixed input navigation to use the actual chevron and revised strip order/hidden-badge tests. Tested scan vs open, unread count, Mark unread, Save/Dismiss/Undo, Saved, Dismissed, Restore and Move to inbox. Tab, down, Enter, Escape and scrolling a 30-line Markdown answer keep list and actions in place. Measured separate sender/title/time cells, heading, ticket and action bounds at 658, 1198 and minimum split with 120/160-character titles and `docket-dnc.37.17`. No open Important or Critical finding.
- **Risk:** `repository/store/message.rs` serializes scan, expiry and changes on the common directory lock. Rechecks the selected record before writing, rejects non-owner changes and stale snapshots, validates regular files, publishes atomically. Level 4: lifecycle, table, linked checkout and corrupt-file tests passed. Level 5 CLI scratch probe: four concurrent pairs of main/linked filings, both `jq -e` checks returned `true` (eight distinct records, all unread). File and stdin bodies preserved; conflicting sources and missing context refused. Guard requested a separate literal-path scratch commit; used that form. No changes to pull show or guard paths JSON, shared config, or approval machinery. No outstanding critical or important risk identified.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited **0** at merged HEAD. Window: 565 passed, 0 failed, 0 ignored. Final output included:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (946 tests, 0 expectations)
Ran 10 tests in 0.262s
OK
```

`docket check` in main: valid, no errors; unrelated tracker warnings. `git diff --check` clean. No remaining build work known.

## Not verified

No live desktop, real agent delivery, browser, remote machine, native macOS session, crash/power-loss simulation or real 30-day wait. Expiry tested with injected timestamps. Layout tests check geometry and use truncating cells, not glyph-by-glyph OCR. No dedicated slow-disk UX test. No separate watcher latency measurement. Review was in-session, no subagents.

## Try it

Native desktop, not a web preview: no devserve unit, URL, database, walkthrough JSON or video. Coordinator owns installation and relaunch. From an enabled test checkout with this build running, seed one message:

```sh
docket message new --from Atlas --asked 'Does scanning titles mark them read?' --title 'Reading messages' --body 'No. Only opening a message marks it read.' --evidence docs/specs/docket.md
docket message ls --json
```

Open Decisions → Inbox. The badge should stay unchanged while scanning. Open Reading messages: the badge drops and your question appears above the answer. Save, Undo, then Save again. In Saved, dismiss it. Restore from Dismissed and check that it returns to Saved, not Inbox. Move to inbox, open and mark unread. Work approvals and the footer should not change.
