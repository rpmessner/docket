# docket-dnc.9 — shared ticket and document drawer

Ready for Ryan’s prototype check on `feat/docket-dnc.9-drawer`. Drawer commit `65869189d73f0756a62d3226e9b99991bf9b8fae`. Both commit hooks passed; clean worktree, no push or ticket changes.

## Try it

Build `docket-cli` with default features. In a window configured for docket, select docket-dnc.9 on Board, follow docket-dnc.7 under Waiting on, open report.md, then Back to docket-dnc.7. On Graph, select docket-dnc.7: the same drawer appears alongside the highlighted graph. Below 860 logical pixels, the drawer replaces the content. Close returns to the originating screen. With the intended window PID selected, the equivalent controls are `docket ui send graph`, `docket ui send select docket-dnc.7`, `docket ui send document report.md`, `docket ui send back`, `docket ui send close`.

Metadata, open-first dependencies in both directions, documents including evidence, and a link for a waiting question precede the text. The Questions screen itself remains docket-dnc.10. The window reads files, never edits tickets, questions or documents. Navigation, including refusals, goes through the table and journal.

`pulldown-cmark` 0.13.6 with default features off feeds window-owned blocks: Heading (three sizes), Paragraph, Code (monospace, wrapped), Table (grid), Rule. Blocks carry quote, nesting and list/task markers; spans carry strong, emphasis, code and link styling. Task boxes are read-only. Front matter is suppressed. Ticket links matching listed build files open locally; no external link launching or additional document history.

## State copy

- Nothing selected: “Pick a ticket to read it here.” (footer hint on Board and Graph where space permits).
- Empty ticket: “This ticket has no text.” Empty document: “This document has no text.”
- Missing or unreadable: “Could not read builds/<id>/<name>. Check that the file exists and is readable text.” Back remains available.
- Removed while open: “<id> was removed. Close this drawer and pick another ticket.”
- Listing failure: “Could not list documents. Check the build directory permissions.” Empty sections: “None”. Question link: “View open question →”.

## Evidence and UX critique

Public captures in `builds/docket-dnc.9/evidence/`: `board-idle.png`, `board-reading.png`, `graph-reading.png`, `narrow-ticket.png`. All show docket’s own tickets. The remaining `ui shot` captures are local only, relative to the build worktree under `target/check/shots/`: `graph-document.png`, `long.png`, `report8.png`, `all.png` (fixture ticket with every construct, table/code and open question), `rendered.png` (fixture document), `empty.png`, `missing-final.png`, `unreadable.png`, `removed.png`. No fixture or local-path document pictures copied to public evidence.

- Important, state visibility: moving an open file initially left the old text visible. The reload task had taken the watcher. Shared it with the drawer, repeated the move and captured the actual missing state; Back worked and reopening the absent name was refused.
- Important, typography: generic fonts flattened emphasis and long code clipped at the right edge. Selected installed families with bold/italic and monospace faces and wrapped code. Confirmed distinct faces and a readable grid in the final images.
- Minor, affordance: Back looked like static text. Gave it a contrasting background and accent label. External Markdown links remain styled but inert as specified. No branding guide applied. Ryan’s visual comparison and physical input feel are outstanding.

## docket-dnc.21 — graph click tolerance

`8e9682e0d823a97af0fae5ceea0053bef307040a`. Reproduced through GPUI dispatch: press, move 3 px and release returned no selection. Up to 4 logical pixels per axis now stays pressed. Beyond that the first pan uses the original press point. Regression now selects test-1.1 and records a click without drag_end. The longer drag test still records one press and one end with the full [30, 15] delta.

## Review against e85003ec6cf92794140220e81db5375125c404e5

### Standards

Ready. No protected config changes, new expectations or core UI dependencies. No write path for drawer actions. `git diff --check` clean.

### Spec

Ready for Ryan’s check. Both origin paths, back, graph selection, pointer dispatch, narrow replacement, document errors and Markdown covered. The Questions destination is intentionally a placeholder; verified the link appears on a fixture with a real open question. No assessment of answering or merge approval.

### Risk

Dependency checks passed with only pulldown-cmark and unicase added. Navigation now distinguishes GraphReading/GraphDocument and Document; consumers matching only Graph should account for these. Table tests and real socket commands retained epic, selection and zoom on document return. A traversal target was refused; reads require listed names and `openat2` beneath the repo without symlinks. Binary evidence takes the unreadable-text path. Minor residual performance risk: `drawer.rs::refresh_drawer` reads the selected document synchronously on selection or reload, not every frame. Very large files were not benchmarked.

## Final verification

`scripts/gate.sh` exited 0. Format and workspace Clippy clean, 105 Rust tests including doc tests passed, 0 failed (28 window tests). Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (103 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.255s

OK
```

`docket check`: `{"valid":true,"errors":[]}`. Full log: `target/check/final.log`. Used isolated config, state, runtime, headless Sway and PID-targeted commands. Test windows and display closed by PID. As agreed, the coordinator owns teardown of the extra isolated hc session under `target/check/run/herdr-core`; no core was stopped or restarted.
