# docket-4kb.1 · Rail

Ready for coordinator review. `feat/docket-4kb.1-rail-kit` is clean at `d8152e5b0c5c8444bc199860325dae614037711b`, including integration `fc0a461`. No push, PR, ticket close or live window. No child terminals.

- `8a9ba62b727ff81f8943f4faef60b32ea11e22fa` added the shared controls in `crates/docket-window/src/kit.rs`, converted the List filter/sort groups, both step cards and pull actions, and added offscreen tests.
- `6da7bd2dac05c766175a48732302c676c6e0a479` scoped Tab handling to the panes, added keyboard disclosure coverage and matched the pull title layout in docket-4kb.7. `pull_title_line` matches `c8bbca5`. `git merge-tree --write-tree HEAD c8bbca5` found no conflicts. Both builds touch `pulls/view.rs` and `input_tests.rs`.
- `d8152e5` merged the requested integration tip. The only integration change in production window code was the gesture trace.

## Evidence and differences from Rail

Whole-window GPUI captures at 1× in `builds/docket-4kb.1/evidence/<change>/{before,after}.png`. Same temporary alpha project, 36 tickets, two steps and stub GitHub response. Before used the pre-Rail controls on `7f8413e5` with the fixture only. Kit before is a reference sheet of old button and filter styles at rest, not a shipping screen. After shows the nine controls in five states. All seven after files were reproduced byte-for-byte by the merged-head gate.

RGB differences from the picked PNGs:

- `kit`, `list-658`, `step-658`, `pull-658`: none.
- `list-1198`: 4,664 pixels, x1047–1193 y51–82. Show decisions keeps its words and count instead of the chevron and count.
- `step-1198`, `pull-1198`: 3,384 pixels each, x668–774 y51–82. Focus tickets keeps its words instead of the chevron. These desk controls are explicitly deferred. No other differences.

UX critique of the renders: balance, whitespace, rhythm and grouping pass. The two rails fit at 658, List columns stay aligned and both step cards start with Done. Clickability, state visibility, primary action clarity and discoverability pass for the pictured controls. Secondary outlines stay visible on the rich card. Off dots are hollow. Close has a 32px square inside a 66×32 target, up from about 63×32. One major issue outside the short sample was fixed: the 160-character opened PR subject measured 991px wide starting at x45 in a 658px window. It now wraps in its cell. Collapsed subjects clamp to two lines with an ellipsis per t1fx. Brand lens skipped, no brand guide.

## Review

Reviewed the Rail diff from `7f8413e5b1b02374f39e535c524f86781cb5ea55` through `6da7bd2` and checked the final diff against `fc0a461` separately.

- Standards: fixed prohibited test writes and interior mutability, made style matches exhaustive and separated the pull toolbar. No protected changes or lint exceptions. GPUI owns focus and click events. No new record state machine. No open critical or important finding.
- Spec: fixed the opposite action order, inconsistent wording, hidden-map focus, List Enter falling through to ticket navigation, and title overflow. `input_tests/kit.rs` checks both step cards, real filtering and sorting, keyboard activation and disabled tab skipping, Close tooltip on keyboard focus and measured text. `wake/steps/rich.rs` checks the focus pixels and keyboard disclosure. Measurements cover List at 548/658/1198 and Decisions at the minimum split, 658 and 1198. Ticket and pull titles are 160 characters, ID `docket-dnc.37.17`. Step instructions use up to the core maximum of 120 characters. No open critical or important finding.
- Risk: scoped Tab dispatch so it does not also advance the adjoining graph. The safety check is that a focused segment changes the result set instead of opening a ticket, while Enter in search still opens the first result. `rail_keyboard ... ok`, `list_search_is_private_and_keyboard_opens_a_result ... ok`, `rail_close ... ok`, `step_disclosure_keyboard ... ok`, `step_checkbox ... ok`. Existing approval checks and action callbacks remain in place. No persistence, wire, public API, shared config or concurrency changes in Rail. No open critical or important finding. Unconverted screens and unrelated integration changes excluded from the product review.

## Verification

19 focused tests passed. Final `DOCKET_RAIL_SHOTS=$PWD/.pi/rail/merged CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Full output in `.pi/rail/merged.log` in the build checkout. Format, clippy, workspace tests and platform boundary passed. The two missing-field warnings were CLI test output, not compile warnings.

```text
test result: ok. 473 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (840 tests, 0 expectations)
Ran 10 tests in 0.251s
OK
```

`git diff --check` clean. Main `docket check` valid with unrelated epic and claim warnings.

## Not verified

No live owner desktop, external screen reader, real forge or real approval. Inspected the shared name used for Close's tooltip and accessibility label. Tested focus tooltip and keyboard click offscreen, not a live screen reader announcement. This is native GPUI, so no browser preview unit, URL, database, walkthrough JSON, recording or video applies.

## Try it

On the coordinator's build, choose List. Toggle Ready off and back on. Use left/right in a group and Space or Enter to activate. Sort by Age. The active sort is filled and the ticket rows retain their columns. In Your steps, compare a plain and detailed step. Both should read “Agent's next step:” and show Done, Add result, Cannot do on the left. Use Add result then Cancel to avoid changing a record. In Pull requests, open a long subject, Tab to the square X, look for Close, then press Enter to return. No approval needed to try it.

To regenerate the synthetic examples without any live actions, from `docket-railkit`:

```sh
out=$(mktemp -d)
DOCKET_RAIL_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib rail_captures
printf '%s\n' "$out"/*.png
```

## Remaining inventory by screen

- Machine bar and setup: machine choices, overflow, switch and view, Add machine, form, retry and Refresh. Projects and picker: grouped projects, counts, choose by name, filter, pin, park, bring back and request decisions.
- Desk and Decisions: Tickets/Decisions and screen tabs, overflow arrows and counts, Focus tickets/Show decisions toggle, other pane close and named back actions. Footer: coordinator picker, focus/start/resume/send again, build-limit menu and global/repo steppers, Clear.
- Board, Backlog and Work approvals: Copy number/Copied on hover and focus without the reserved blank width. Board filters, Done toggle, clear, finished and ready links, question badges. Backlog approval and epic approval. Work approvals and reader: approval scope, Go removal, Backlog moves, confirm/undo, Approved disclosure, question, step and ticket links, Cancel.
- List: preserve search and rows. Removable epic/status chips, clear filters, row links and number copy remain on existing controls.
- Epic map and Graph: status groups, epic destinations, arrows, reset, return, blockers, disclosures, scoped approval and undo.
- Timeline and triage: named bars, Backlog links, Still wanted, Park, moves, stale/epic close, confirmation, undo, reason and dismissal.
- Reader, Questions and Answered: ticket number copy, children, dependencies, documents, question links, recommendation and option controls, evidence, editor, submission, review, resend and set-aside actions. Design: review, previews, Before/After, option paging, retries and named Pick option.
- Steps: remaining image, document, copy, draft, retry, history and review controls outside the pictured action rows. Pull list: Refresh, project and named open links. Pull details: run, screenshot pairs, evidence, checklist disclosures, ticket, design/image loading and retry controls outside the converted actions.
- Viewers and compare: Previous/Next, Fit, Close, Paired/Single, Before/After and external open actions. Context menus: copy, preview, open, switch, tab selection, pin/unpin, resend and send back with existing shortcuts.
