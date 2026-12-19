# docket-4kb.1 · Control kit · design only

I recommend **Rail**. It keeps the status colours used by tickets, distinguishes multi-select filters from exclusive sorting and leaves more space at 658. **Orbit** makes the on/off distinction more explicit with checks and puts an icon beside the words on common actions. Neither direction removes the words from decisions. Both put Done → Add result → Cannot do on the left of both step cards and use “Agent's next step:”.

Source: e8a700d4fa678c1c11b7b86f750b441e4fdb7342. Throwaway commits d358ab2 and 464d88c. Do not merge. No product build, preview, Try it, browser or scratch terminals. No Herdr source found under ~/dev: used the existing matched Docket theme and bundled Lucide assets per t1fx; no owner window touched. Data, state and flow diagrams skipped: no table, event or workflow changes. This is a choice of appearance, not an implementation of keyboard behaviour or tooltips.

## UI and evidence

Folder: ~/dev/utils/docket-kit/.pi/design/docket-4kb.1/ (inventory.md and seven change folders). In each pair Rail is first, Orbit second. Verified all 14 PNGs byte-for-byte against pr-assets 5b86c72595b721d987cb48f9bd88ccd1253b7d0f. Two current List baselines list-658/today-658.png and list-1198/today-1198.png are local only.

### kit — Rail: squared tools and filled primary; Orbit: circular tools and outlined actions
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/kit/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/kit/orbit.png?raw=true

### list-658 — Rail: grouped status dots and sort; Orbit: checked pills and sort
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/list-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/list-658/orbit.png?raw=true

### list-1198 — same choices, with Show decisions and count
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/list-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/list-1198/orbit.png?raw=true

### step-658 — Rail: filled Done; Orbit: icons and words
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/step-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/step-658/orbit.png?raw=true

### step-1198 — same two cards in the narrow Decisions pane
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/step-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/step-1198/orbit.png?raw=true

### pull-658 — Rail: square Close and filled approval; Orbit: round Close and checked approval
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/pull-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/pull-658/orbit.png?raw=true

### pull-1198 — same choices beside the epic map
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/pull-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5b86c72595b721d987cb48f9bd88ccd1253b7d0f/docket-4kb.1/pull-1198/orbit.png?raw=true

## Checks and review

GPUI Shell::shot at 1×, synthetic scratch repositories, 36 tickets across six epics including docket-dnc.37.17. 16 distinct PNG hashes. Inspected each whole render at full size. No overlap or mid-glyph cut in the delivered images; existing List ellipses retained. The fixture chooses a window height ending at a complete row, not a crop. GPUI target probes in .pi/design/{rail,orbit,today}.log: List minimum inner gaps Rail 4, Orbit 6, today 8 px, right edges 571/599/534 at both widths. Step inner gaps 10 px (8 between borders), rightmost rich action ends at 283/341 narrow and 1063/1121 wide. Pull toolbar minimum gap 418 narrow / 178 wide, Close ends 12 px inside both windows. Sheet rows 62 px + 6 gap, control height ≤32 plus 2 px focus per side, five equal columns about 192 px wide. Show decisions target 152×32 vs today's 145×30 inner; Focus tickets 120×32; Close 66×32. Smaller icon artwork does not define the target.

UX critique: major composition issue (partial bottom row) fixed by viewport height. Major affordance issue (Rail secondary actions disappeared into rich card) fixed with muted stroke. Colour: replaced colour-only off dot with hollow mark; Orbit uses checks. Hierarchy: one primary per card. Density: both groups fit on one line without altering List rows. Typography: common 13px follow-up and wording; no further issues in pictured controls. Brand lens skipped: no mood/voice/tokens file. Long PR subjects can clip in today's split reader; reported separately, used a shorter realistic PR subject here. The long ticket titles remain. Static samples show rest, hover, active, disabled and focus. Existing loading, partial, empty, error and saved copy unchanged (e.g. No matching tickets, Nothing needs you here, No open pull requests, Saving…, Refreshing…, Retry). No new service states.

### Standards
Fixed lint violations and ignored fixture. No protected files changed. No critical or important outstanding design finding.
### Spec
Fixed undersized Show decisions target, action ordering, wording and clipping in pictures. No row redesign. The kit sheet is a proposal; surrounding unrelated chrome stays current. Interaction and assistive-tech testing belong to the selected build.
### Risk
No wire, public API, persistence or shared config changes. Test thread selects the style; scratch fixture alone writes made-up records. No live terminal started. No outstanding cross-module risk identified for these pictures.

### Gate
KIT=rail, orbit, today focused control_studies runs passed. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` passed format, clippy, workspace tests (window 461 passed, 1 ignored), cargo-deny and platform boundary, then stopped: `text guard violated: crates/docket-window/src/input_tests/kit.rs: ignored test`. Replaced ignore with a normal temporary-output test and checked `cargo test --locked -p docket-window --lib control_studies`: 1 passed, 0 failed, 0 ignored. `git diff --check` clean, main `docket check` valid with unrelated claim warnings. Full gate rerun waived by t1fx for mockups; not claiming full gate green. Remaining: owner picks, then separate product build.

## Inventory and icon contract

# Window controls · docket-4kb.1 · e8a700d4

Source: crates/docket-window/src (including machines/view). Sizes approximate logical px at default scale. B = button, label + 30 × 32; C = compact, label + 18 × ≥28; F = chip, label + 14 × 22; T = tab, label + gutters × ~32; R = full row/card, variable width × ≥24; L = text link, words × ~18–24; M = menu item, menu width × ~28. Y writes or sends, P saves preference/configuration, – navigation/view/clipboard only. Variants with counts, dynamic names and pending/locked forms inherit their row. Same proposals on remote surfaces where offered; never add a local write to a read-only view.

|Where|Current words|Kind|Record|Proposal|
|---|---|---|---|---|
|Machine bar|Local, machine name, +N, Switch machine, Change machine view|T/B|–|grouped choice, overflow menu|
|Machine setup|+ (Add machine), Name, SSH address, Cancel, Add, Retry, Refresh|B|P except Cancel/reload|keep words; refresh icon|
|Projects|All projects, project name, Projects, Choose project, project count, Needs you count|T/R|–|grouped choice + picker menu, keep counts|
|All projects / Decisions|Choose project by name + count › for Steps, Work approvals, Answered|R|–|menu with names and counts|
|Picker|Type to filter projects, Filter projects, Choose name, parked projects|R|–|keep search + menu rows|
|Picker|Pin, Unpin, Park, Bring back|C|P|keep words|
|Requests|Review, Add, Decline, Not now|B|Y except review|keep words|
|Desk|Tickets, Decisions; Board, List, Timeline, Graph, Backlog|T|–|grouped choices|
|Desk|Focus tickets, Show decisions|B|–|icon toggle|
|Decisions|Questions, Your steps, Work approvals, Pull requests, Answered; ‹ › with pending counts|T|–|grouped choice + edge icons, counts remain|
|Pane|Close, Back to question, Back to questions, Back to answers, Back to ticket|B|–|close icon; keep named returns|
|Footer, coordinator selector|Focus, Start coordinator, Resume coordinator, Start, Resume, Use this one, Start a new one, Send again|B/C|Y except Focus|keep words|
|Build limits|Builds n/m, Set build limit|B|–|menu trigger with live count|
|Global / Repo|−, +, Clear|B|P|grouped stepper, Clear in words|
|All ticket rows / drawer|Copy number, Copied|inline ~123×20|–|files icon on hover/focus next to ID; use ID + icon as target, not a blank 123px reservation (Board, Backlog, Work approvals); List layout unchanged|
|Board|All work, Blocked only; Show Done / Hide Done; Clear filters|F|–|grouped choice, toggle, words|
|Board|Finished projects, View all, Ready / in review, ticket, epic, question badge|R/L|–|keep counts and named links|
|List|Search ID or title / (remote: Search tickets), Status Ready / Building / Blocked / Done, Sort by Priority / Age / Last change|R/F|–|search stays, multi-select toggles vs exclusive choice|
|List|Epic · id ×, Status · state ×, Clear filters, ticket, epic|F/R|–|removable chips, words, row links|
|Epic map|All, Active, Idle, Cross-blocked, Finished; epic, Outside epics|F/R|–|grouped choice, named rows|
|Graph|Epic map, ←, →, Reset view, Back to name, Needs project, Show less, blocker expansion, cards|B/L/R|–|keep named destinations + Reset view, icon arrows, disclosure toggle|
|Graph|This epic · Approve n, All epics · Approve n, Undo|B|Y|keep words and scope|
|Timeline|ticket / epic bar, Backlog link|R|–|named targets; pan/zoom gestures unchanged|
|Timeline / Backlog|Still wanted, Park, Move to Backlog, Close as stale, Close epic, Confirm close, Confirm, Undo|C/B|Y|keep words|
|Backlog|Approve, Use epic approval|C|Y|keep words|
|Triage|Reason (optional), Cancel, Dismiss|R/C|–|keep words|
|Reader|Children, Waiting on, Unblocks, Documents, View open question, ticket links|L/R|–|named links|
|Work approvals / reader|Approve, Approve separately, Remove Go, Move to Backlog, Keep in Backlog, Approve all ready, Confirm, Undo, Undo Go|C/B|Y|keep words, one primary|
|Work approvals|Approved n, Show, Open question, View step, ticket, Cancel|R/C/L|–|disclosure toggle, keep words|
|Questions / Answered|question, recommendation, option, evidence, preview, document, URL, Change answer, write answer|R/L|–|grouped choice or multi-select; named links and editor|
|Questions|Accept, Not now, Ask for more evidence, Send choices, Send answer, Resend, Send again, Review question, Set aside|B/C|Y for submissions|keep words|
|Design|Review options, View n images, preview, Before / After, option paging, Retry images, Retry|R/B|–|named previews, grouped choice, arrows, keep retry|
|Design|Pick option|B|Y|keep option name|
|Steps (plain + rich)|Mark done: instruction, Done, Done & send, Send reason|26²/B|Y|checkbox + words|
|Steps|Add result, Cannot do, Cancel, Reason, Result|B/R|– until send|keep words; left Done → Add result → Cannot do, ‘Agent’s next step:’ in both|
|Steps|Show / Hide, Open, Show actions / Hide actions, View image, Retry, Copy / Copied, Copy draft, Review step|B/L/R|–|disclosure toggle, keep named links, Copy icon|
|Pull list|Refresh, project, pull title / number, Open pull request|B/R|–|refresh icon + named rows|
|Pull card|Open on GitHub ↗, View run ↗, Review in Questions, View screenshots / pairs, Show / Hide, Tickets, Retry design, Retry screenshot(s), Load image, Retry image|B/C/L|–|named links, disclosure toggle, keep retry|
|Pull card|Approve on Local, Send back for a fix, Send again, Retry notice|B|Y|words; emphasize only current primary|
|Image viewer / compare|Previous, Next, Fit, Close, Paired, Single, Before, After, Open in browser, Open in image viewer|B/C|–|direction + close icons, grouped choice, keep Fit and external actions|
|Context menus|Copy, Copy command, Preview ticket, Open ticket/question/evidence/pull request, Open on GitHub, View screenshots, Show tab, Switch project, Switch to name, Open / Show name|M|–|menu with words and existing shortcuts|
|Context menus|Pin / Unpin project, Send again, Send back for a fix|M|P/Y|menu with words|

## Icon contract (both directions)
Tooltip = accessible name, verbatim: + → “Add machine”; project chevron → “Project picker”; machine picker → “Switch machine”; Files → “Copy number” or “Copy” by context (feedback “Copied”); Refresh → “Refresh”; X → “Close”; chevron-left/right → “Previous” / “Next” in viewer, “Previous epic” / “Next epic” in Graph, “Previous option” / “Next option” in Design, “Previous tab” / “Next tab” in strip; chevron-right → “Focus tickets”, chevron-left → “Show decisions”. Checkbox name “Mark done: {instruction}”. Stepper retains −/+ with “Decrease {scope} build limit” / “Increase {scope} build limit”. Preserve old hit rectangle or larger, center smaller artwork inside it. Tab to actions, Space/Enter activates, arrows within choice groups, Escape dismisses menus. Focus reveals hover-only actions and tooltip. No new icon assets.
