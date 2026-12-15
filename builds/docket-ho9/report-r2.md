# docket-ho9 — Act on a ticket

Branch `feat/docket-ho9-act-on-ticket`, worktree `/home/rpmessner/dev/utils/docket-acton`, HEAD `76390ba5095c2235bd36f648d582ad812103f57c`. The worktree is clean. Merged `origin/feat/docket-dnc.37.3-split-desk` through `3b661f4a68712a1a4203917d413e2d1c026f909b` (#216 and #217) before the final captures and gate. Nothing pushed or installed. No child or scratch terminals.

## Owner-wait investigation

**The owner hold did not hide the ticket.** In a temporary checkout I granted direct Go on an open, parentless task with no blockers, recorded `waits_on=owner`, verified its single projected step was open and named the ticket, and supplied an empty build observation. With that project selected, Work approvals showed **Approved 1** and **Waiting on you**. Clicking **Move to Backlog** actually parked it. A fresh instance of the same fixture also parked successfully through Your steps → ticket → Approval → Move to Backlog.

**All projects → Decisions shows only “Questions” and “Pull requests”**, with badges for nonzero counts. No “Your steps”, “Work approvals”, “Answered”, step cards or Approved list are rendered there. There is **no on-screen instruction** to choose a project for the missing tabs. “Choose a project for Your steps, Work approvals and Answered.” appears only in `docs/specs/docket.md` §44. The initial all-project test failed at `missing Work approvals`, before it could look for a row. `view/panes.rs::decision_items` and `desk.rs::route_scope` have this restriction on the base as well. This identifies a way the owner could have missed it, not proof of his actual scope. As agreed, no combined queue was added. The retained test verifies the restriction, then selects alpha and parks from its Approved list. Combined approvals are a coordinator follow-up.

All-project question cards now open the local reader from their attached ticket or a ticket evidence link. Previously the attachment was plain text and ticket evidence opened the read-only preview. The new test starts from beta, opens alpha’s question under All projects and approves with identically numbered tickets in both checkouts. It verifies only alpha gained Go, uses Undo and closes back to the question. Non-ticket evidence still uses the existing routes. All-project steps cannot be tested there because they are not shown.

## Try it

Native GPUI, not a browser app. No docket registration in devserve. No preview unit, owner, URL, database, browser seed, walkthrough JSON, recording command or video. The headless fixture uses disposable Git repositories and the real window input handlers. To run from this worktree and regenerate the six after pictures in a fresh folder:

```sh
out=$(mktemp -d)
DOCKET_ACTION_SHOTS="$out" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --lib --locked -- approved_work:: links_and_results inline_actions go_wording_on_graph_and_reader
printf '%s\n' "$out"
```

After the coordinator installs the branch, try these without changing any live owner records:

1. Choose a single project. In Your steps click an attached ticket number, then Approval. Direct approval offers Remove Go and Move to Backlog. Inherited approval offers Approve separately and Move to Backlog. An unmarked ticket offers Approve and Move to Backlog. Parked work offers Approve. During a build or with unknown build state the reason is visible and the actions are disabled. Escape dismisses the menu; Close returns to Your steps. Evidence still opens Back to steps.
2. Hover an epic tile or a parent name. Copy number should show Copied, leave you on that view and put the epic ID, not the child ID, on the clipboard. No number is inferred for No epic or an unresolved pull.
3. In Work approvals collapse Approved, scroll up and use Show. The count stays above the scrolling queue. Show reopens the disclosure and scrolls to it. No summary appears with zero approved tickets.

4. Under All projects → Questions, open a question with a local ticket, then click the ticket number. Check the reader's Approval menu and use Close to return to that question.

## Receipts

- **Undo:** direct Remove Go and approved Move to Backlog use the Approved withdrawal/restore path, including inherited parking. Approve on a waiting row uses `mark_waiting`; a new decision uses `approve_new`; parked work uses Backlog MarkGo. Unmarked Move to Backlog uses the optional reason and Park with the triage receipt.
- **No Undo:** Approve separately and approval of work-bearing epics outside the waiting set retain the reader's existing guarded `edit_go` grant. This is the agreed exception from t1fx. Follow-up if receipts are wanted there requires core support. No change to core, owner roles or the remote reader.

## Evidence

Relative to this report. Before: base product with only the capture fixture added. After: final HEAD. Both use the same temporary data and window dimensions, at 2× scale. All 12 files have distinct SHA-256 hashes, none matching a mockup. 1316 × 1860 or 2396 × 1860 pixels.

| Change | Before | After |
| --- | --- | --- |
| reader-658 | [before](evidence/reader-658/before.png) | [after](evidence/reader-658/after.png) |
| reader-1198 | [before](evidence/reader-1198/before.png) | [after](evidence/reader-1198/after.png) |
| numbers-658 | [before](evidence/numbers-658/before.png) | [after](evidence/numbers-658/after.png) |
| numbers-1198 | [before](evidence/numbers-1198/before.png) | [after](evidence/numbers-1198/after.png) |
| approved-658 | [before](evidence/approved-658/before.png) | [after](evidence/approved-658/after.png) |
| approved-1198 | [before](evidence/approved-1198/before.png) | [after](evidence/approved-1198/after.png) |

### Differences from the picks

- These are single full windows, not annotated multi-state sheets. Native chrome, fonts, palette, footer, project marks, divider, spacing and existing controls remain. The fixture uses alpha/beta and test IDs, route-filter work and a small Read me epic rather than Harbor. At 1198 the existing split determines pane widths; the reader occupies the existing right reading pane and Close restores Steps, rather than displaying two miniature mockup panels.
- Reader revision: the approved state now uses a green bundled circle-check and green text, including inherited approval. Not decided uses a needs-you square and text; Backlog stays muted and the lock reason uses warning ink. The picker chevron rotates when open. A right-aligned 184 px overlay under Approval has separated menu rows and greyed disabled actions. Existing ticket metadata and relationships remain. Captures show the direct-approved state; tests cover inherited, unmarked, parked and locked states. Native metrics and text wrapping differ from the mockup.
- `approval_overlay_preserves_body_and_fits_window` reproduced the old 72 px shift at 658. At both widths it now verifies identical body bounds, menu alignment below the button, containment in the window, green state ink and outside-click dismissal. Both reader after pictures were replaced after the merge. The other four after pictures matched the merged captures byte for byte.
- Numbers: the capture shows one hovered Board tile, not a composite inventory. The copy affordance is text with a border rather than a copy icon. Space is reserved for the reveal so rows do not jump. Line and card placement follows each existing layout. Compact-capable Board cards may also reveal an ID already present in full metadata. The finished summary falls back to its original text if the project IDs and counts cannot safely reproduce the summary.
- Approved: the pinned strip is below existing notices, above the scrolling pane, and uses the actual count (7). Captures show the initial queue, not a second scrolled frame. The original disclosure, including its position before the separate Blocked summary, and receipts remain. Tests check jump, reopen and pinned position at both widths.

## Review against 508aa15d931425d90383f99c0d89056d6c23cc56

- **Standards:** fixed overlong render functions and Clippy findings without suppressions. Kept existing Go, triage and disclosure machines and a shared decision-to-actions table. No protected configuration or dependency changes. The history wrapper in steps.rs was cleared with t1fx; rich.rs unchanged.
- **Spec:** fixed capture of Escape while typing a reason, the return from step links, duplicate history row identities and copy targets intercepting navigation. Headless checks include plain and multi-action steps, retained evidence previews, keyboard and click menu input, document exclusion, lock, Undo, new/parked grants, parent copying on Board/List/Work approvals/Backlog, all-project questions and pulls, ambiguous pulls, history, and pinned count navigation. No known outstanding critical or important finding.
- **Risk:** guarded receipt writes by checkout and rechecked the build reading when confirming a reader park. Grouped checkout approval/Undo and busy/stale checkout tests exercise actual temporary stores. The gate also covers existing wake retries, graph navigation, remote views and selection. No persistence format, wire, public API, shared configuration or worker changes.

## Not verified

No interaction with the owner's window, clipboard, live builds or owner store. No live desktop, macOS, or browser run. No pixel-by-pixel comparison of every listing or keyboard path. Graph Back/Needs, compact Board variants and closed-ticket exclusion were not each given a dedicated clipboard/menu test. The final run included the step checkbox and Mac test merges. All six freshly generated after captures matched the evidence files byte for byte.

## Commits

- `73c46b45322cbdecd6289e84827f0343a207aad9` reader
- `87e0013b88477e04626ee065dab6e42948210512` step routing
- `b984bec174ec001ab32fdf46ad7dbe6b23f2d185` number reveals
- `ec5f8c905418e133ad4a411e83e879d56c28e787` pinned Approved count
- `f0d9d82cab9acef842b9ba02b61cda1bd977e508` review fixes and additional coverage

- `7f6bff0619b91f5ca292f794b52e92dd59921ea2` reader state icons, colors, anchored overlay and bounds tests
- `e5a4f4cc1341f5f5c6de7cc4d3a291a669734723` integration merge through #216
- `74136b1865759943256928bb37ed9f2d0e281815` combined question ticket links and owner-wait tests
- `76390ba5095c2235bd36f648d582ad812103f57c` integration merge through #217

## Final gate

`CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full local output: `/tmp/ho9-gate-217`. Selected output:

```text
test result: ok. 449 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 49.59s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (799 tests, 0 expectations)
Ran 10 tests in 0.238s
OK
```

`git diff --check 3b661f4...HEAD` clean. Main-checkout `docket check` valid with unrelated claimed/nothing-running warnings. Publication and ticket close remain with the coordinator.
