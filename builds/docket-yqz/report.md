# docket-yqz: README window guide

Commit `c7fcbb1499c8721b04e125ce266f778710934a9d` on `docs/docket-yqz-readme`. Only `README.md` changed. The worktree is clean. `git merge origin/feat/docket-dnc.37.3-split-desk` returned `Already up to date.` The integration ref was still `c97e4ad283d778c0daca5cf33da11e0f904546dd` after the gate. No push, PR or ticket changes.

## Window audit

README lines at the commit above. Source paths start at `crates/docket-window/src/` unless marked `core` or `cli` for the corresponding crate's `src/`. The table includes retained controls and behaviours checked alongside each correction.

| README | Statement or correction | Evidence |
|---|---|---|
| 54–61 | Ticket and Decisions tab order. Inbox first, Questions default. Hide decisions / Show decisions sidebar icon and count, not a Focus tickets text button. Narrow Tickets / Decisions switch below 860. | `view/panes.rs:97–179,182–246,431–435`, `desk.rs:107–112,507`, `input_tests.rs:148` |
| 61–64 | Independent scroll, shared map, reselection, Graph camera and Timeline range | `input_tests.rs:364`, `overview.rs:102–176`, `control.rs:412–456`, `input_tests/pane_pulls.rs:240–304` |
| 66–71 | Ticket fills the pane, fixed number, Close and actions. Previously promised a direct click on a Decisions tab, but the reader covers those tabs. Escape / Close returns through the ticket. | `view/panes.rs:469–514`, `drawer.rs:171–313`, `go/reader.rs:193–229`, `view.rs:332`, `navigation.rs:27–30,51–54`, `input_tests.rs:2022,2107,2534` |
| 73–74 | Board Copy number icon copies ID, check means Copied | `board.rs:792–814,847`, `number.rs:21–28,50–96,110–157` |
| 76–78 | Repo changes close the reader but keep the repo's place and drafts | `desk.rs:265–322`, `input_tests/projects.rs:709`, `input_tests/history.rs:249–283` |
| 80–84 | Drag the gap, cursor only. F6 shows the frame. Left/Right 10 px, Escape cancels, double-click resets to 65%, saved share and minimum widths. | `divider.rs:9–64,161–186,200,248–267` |
| 88–94 | Approved → In hand expands. N stalled is a tooltip, not a link. Look in Work approvals → Stuck · nobody on it, not a Stalled section. | `view.rs:12,395–418`, `go/pickup.rs:160`, `go/view/ledger.rs:14–108,150–186`, `core/stalled/ledger.rs:40–55,109–129`, `input_tests/wake.rs:3103` |
| 95–108 | Finished and Close epic, map threshold, Outside epics, No epic, selection, return, counts. Three default lanes rather than four permanent columns. Blocked only / Show Done. | `overview.rs:28–32,125–142,242,476,511`, `backlog.rs:498–510`, `board.rs:15,62–121,380–417,593,684–745`, `input_tests/board_lanes.rs:224` |
| 109–112 | Graph arrows and counter share the category. Jump by counter, zoom icons and percentage reset. | `graph/breadcrumb.rs:203–244`, `graph/breadcrumb/jump.rs:126–164,182–202`, `input_tests/board_lanes/breadcrumb.rs:28,114,138` |
| 112–121 | Map batch approval and ID preview, Needs, +N, local links, Back to, Escape and active graph motion | `graph/batch.rs:131–227`, `graph/map/links.rs:8–113,152–230`, `graph/map.rs:86,197–231,274–305`, `input_tests.rs:2707` |
| 122–123 | List ID/title search, Status and Sort by | `list/view.rs:318–319,357,402` |
| 124–128 | Timeline date strip, legend and idle ordering, Backlog last. Hover or Tab reaches the three actions and Copy number. | `timeline.rs:28–68`, `core/ages.rs:37–56`, `timeline/view/chart.rs:60–95,159–232`, `timeline/view.rs:165–169,228–240`, `timeline/triage.rs:292–300`, `input_tests/wake.rs:798–829`, `input_tests.rs:2135` |
| 129–134,182 | Backlog lists both new and kept, not just parked tickets oldest first. Approve epic + N skips kept/ineligible descendants. Kept actions and Undo. | `backlog.rs:685–705,781–869,550–582`, `go/new.rs:113–149`, `view/panes.rs:156–168`, `input_tests/wake.rs:3456` |
| 135–138 | Inbox unread count separate from decisions. Open marks read, Mark unread, Save, Dismiss and Restore to previous folder within 30 days. | `view/messages.rs:92–98,235–256,294–296,413`, `view/messages/reader.rs:35–46`, `view/picker.rs:246–275`, `core/repository/store/message.rs:14–27,203–209,231–241`, `input_tests/messages.rs:149–175` |
| 139–146 | Recommended choice and design pick below pictures. Step links, Copy, Done, Add result, Done & send, Cannot do, Show done, receipts and return. | `questions/cards.rs:872–911,955–964`, `questions/design/view.rs:264`, `steps.rs:42–54,89–96,211–262,338–358,429–461,565–614,659–720`, `evidence.rs:328` |
| 147–153,212–214 | Approvals first, other actions next, waiting last. Oldest within group for one project or all. Hover/focus holds order. Picture controls below, Single / Paired. | `pulls/order.rs:22–79`, `pulls/view/actions.rs:49–95`, `viewer/dock.rs:131–138`, `viewer/compare.rs:121–122,215–222` |
| 152–153,240,249,262,268,296 | Local button actually reads Approve on Local, not Approve. Saving… replaces its text. Card uses Send back, not the longer context-menu label. Same approval receipt semantics. | `pulls/view/actions.rs:141–159,178–222,265–273`, `kit.rs:181–199`, `pulls/view.rs:332–334`, `pulls.rs:430–492`, `menu/popup.rs:133` |
| 155–167 | Needs your decision replaces separate New, Finished epics, Awaiting approval and Blocked headings. Eligibility, batch preview and confirm, Undo, badge and alerts. Approved → Waiting on you links and inline owner steps. | `go/view.rs:97–151`, `go/new.rs:113–169`, `go/view/awaiting.rs:159–217,255–285`, `go/receipts.rs:45`, `go.rs:137`, `alerts.rs:236`, `go/view/ledger.rs:62–74,205–208,261`, `drawer.rs:371`, `steps.rs:401–426` |
| 168–172 | Merge approvals, not Merge. All, /, Escape, Back to list, Change answer. | `answered.rs:36–41,130–143,206–208,239–240`, `questions/cards.rs:908` |
| 174–182 | Reader says Approved through epic. Approval menu offers Approve separately or Remove Go, not Withdraw approval. No inheritance means Backlog. Move to Backlog is also beside Approval. The approved reader action is immediate, not a reason prompt. | `go/reader.rs:18–35,74–89,134–153,224–254,323–347`, `go.rs:299–305`, `backlog.rs:293–307,399` |
| 191–195 | Top tabs and Projects picker, search and keys, pins, shortcut priority instead of guaranteed buttons | `view/picker/shortcuts.rs:50–66,107,184–228,256–308`, `view/picker.rs:13,176–232,450` |
| 197–203,674 | Project tab badge breakdown, pulls first. Project cap 9+, overflow arrow 99+, warning mark and notifications. | `view.rs:21–25,170–183,257–274`, `view/picker.rs:246–275,357–360`, `view/strip.rs:155–183,309–313`, `input_tests.rs:1242` |
| 205–218 | Park / Bring back, parked pulls, All projects grouped finders. Inbox newest first, questions oldest first. Project-specific choosers. | `view/picker.rs:409–452`, `input_tests/projects.rs:155–257,443,709–791`, `view/messages.rs:82–112`, `questions/cards.rs:311`, `view/panes/choose.rs:15–19` |
| 220–223 | Navigation history and keyboard shortcuts do not replay actions | `input_tests/history.rs:92–166,203–249,343–367,447` |
| 225–235 | When to send a message, new, ls, show, --from, --ticket or --asked, title, body and ID | `cli/catalog.rs:722–768`, `cli/message.rs:10–27,53–75`, `core/repository/store/message.rs:62–78,187` |
| 541,547–548,579–581 | Start coordinator / Start, build limit menu variants, Focus rather than clicking the coordinator name, global coverage status | `connection.rs:164–182,253–277,304`, `builds.rs:71–85,213–241` |

## Outside README, not edited

- `docs/specs/docket.md:653,727,751–758,852,1001` still describes the old Backlog order, approval groups and Stalled section, and oldest-first pull ordering across projects. `docs/specs/work-approval.md:62` also uses Awaiting approval.
- `docs/specs/pull-approval.md:89–91` describes a confirm question for tracked repos and uses the long Send back label. The current local card writes a receipt and says Send back. The long label still exists on the menu.

## Review against c97e4ad

Standards: ready. README only, existing structure, one short CLI subsection, no screenshots or private data. Fixed the shell example during drafting to use a sample ID rather than angle brackets. No open findings.

Spec: ready. Corrected stale controls and behaviour listed above, including the distinction between first tab and default. Checked the renamed pull controls against the rendered button labels rather than test hit names. No open findings. The neighbouring ticket-form passage was not changed.

Risk: `git diff --name-only c97e4ad...HEAD` printed only `README.md`. No change to persistence, APIs, config, wire formats or concurrency. No open findings. No product changes to judge.

## Verification

`git diff --check c97e4ad...HEAD` clean. `docket check` in the main checkout returned valid, zero errors, 42 warnings (41 uncommitted ticket reminders and docket-4bo.13 claimed with nothing running). The worktree commit hook also printed ticket warnings for docket-akf and docket-e7x. No records changed by this build.

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0. Rust result lines summed across invocations, including the repeated boundary check. Fixture output included question timeouts, missing evidence/recommendation and offline notifications, with no failed tests.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (957 tests, 0 expectations)
Ran 10 tests in 0.246s
OK
Ran 3 tests in 0.000s
OK
Rust totals: 949 passed, 0 failed, 0 ignored
```

## Not verified

No live window, owner records, interactive agents or browser checks. No terminals started. Verified by source, diff and gate, not by running the README commands against a real project. Remaining work: coordinator publication and any separate spec updates.
