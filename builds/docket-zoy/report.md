# docket-zoy: window specs

Commit `5c02bf0e001c9279f9a7000e7b67d202e66c1f6b` on `docs/docket-zoy-specs`. Only the three requested specs changed. The worktree is clean. `git merge origin/feat/docket-dnc.37.3-split-desk` reported `Already up to date.` The integration ref remained `eec288ad173d71fe8b76806ec5befa78499f0633` after the gate. No push, PR, ticket edit, live window interaction or child terminal.

## Evidence

Spec lines refer to the commit above. D = `docs/specs/docket.md`, W = `docs/specs/work-approval.md`, P = `docs/specs/pull-approval.md`. Source paths start at `crates/docket-window/src/` unless prefixed `core/` or `cli/` for the corresponding crate's `src/`.

| Spec | Current behaviour and superseded decisions | Code |
| --- | --- | --- |
| D109–110 | §13: checkout-local reads discover the working directory. Config supplies cross-project paths. `--all` is not a general project selector. | `cli/main.rs:214–241`, `cli/catalog.rs:343–363,841–843`, `core/pull/receipt/store.rs:66–103` |
| D187–193 | Tab height, text size and selected fill (docket-jei), shaded overflow chevrons, count cap and Answered exclusion. | `view/panes.rs:23–60`, `view/strip.rs:111–132,155–183,223–263`, `answered.rs:237–245` |
| D217–224,273,307,509–511; P39–43,86–116 | §§18,21,22c,33: docket-of9, PR #174 replaced both old writers. Approve on Local publishes a receipt per URL and head before notice. Tracked and watch roots differ. Historical diagram and old readers explicitly dated. | `cli/args.rs:160`, `cli/question/new.rs:66–85`, `pulls.rs:470–544`, `pulls/view/actions.rs:178–185,265–273`, `core/pull/receipt/store.rs:103–145,216–271`, `core/store_paths.rs:27`, `core/question/delivery.rs:65` |
| D293–294,371–373,398,1152–1155 | §§22,22a,25 and acceptance 8: docket-dnc.37.3 replaced bottom navigation and drawer. In split view the ticket covers Decisions. PR #232 replaced four fixed columns. | `view/panes.rs:132–146,182–246,469–524`, `drawer.rs:271–314`, `board.rs:380–416,457–497,593–639` |
| D389–400 | Actual unreadable-repo message, empty lane counts, Blocked only reset, Board in Graph's empty message, failed delivery and Resend, missing document and empty ticket. | `model.rs:101–108`, `view/panes.rs:400–417`, `board.rs:457–497,529–541`, `graph.rs:496`, `questions/cards.rs:769–780,911`, `drawer.rs:362,515–517` |
| D418–439 | §31: Board check vs List label and tooltip. PR #238 put the state and Approval menu at the foot of an open ticket. The reader distinguishes inherited, direct, undecided and parked work. | `board.rs:793–804`, `list/view.rs:118–124,472–509`, `go.rs:51–65`, `go/reader.rs:18–35,124–155,193–238`, `drawer.rs:308–313`, `cli/catalog.rs:619–634` |
| D466–469,1029–1046 | §§33,44: docket-y88, PR #254 added Inbox first, not as the default. Six tabs, newest mail first and unread outside the four-queue total. Watch-only retains pulls. Questions still oldest first across projects. | `desk.rs:107–112`, `view/panes.rs:182–246`, `view/messages.rs:92–112`, `view/picker.rs:246–275`, `questions/cards.rs:311`, `view/panes/choose.rs:15–20,60–80` |
| D523–529 | §33: actual build limit button variants and waiting-work prompt. | `builds.rs:71–85,198–241`, `go/view/awaiting.rs:119–145`, `input_tests/wake.rs:3896–3912` |
| D652,664–682 | §34: withdrawal Undo belongs to §36. Timeline and legacy parking prompt for a reason. Approved withdrawal parks directly. PR #131 (docket-s2p) put New before Kept per project. Each partition preserves date order. `ui state` and `triage --backlog` use the unpartitioned order. Kept inheritance and gap controls differ from New. | `backlog.rs:111–124,358–411,612–625,658–720,815–869`, `core/backlog.rs:61–66,87–112`, `control.rs:148–159`, `cli/ages.rs:48–85`, `go.rs:294–310`, `core/repository/write/withdrawal.rs:45–90,161` |
| D743–756; W63–69,115–139 | §36: PR #236 (docket-4kb.10) replaced the reason preview and separate lists with Needs your decision. New uses the linked title, ID and epic count. Gaps show below Keep in Backlog. Legacy cards still show the full proposal and verdict. Filing rules unchanged. | `core/repository/write/decision.rs:51–76`, `core/work_approval.rs:5–23,57–142,220–245`, `go/new.rs:113–154,203–225`, `go/view.rs:58–119`, `go/view/card.rs:5–16,76–119`, `go/view/awaiting.rs:222–337` |
| D769–777 | Finished epics count in the section but not the badge. Legacy ready first, newest within each group, natural ties. Batch only covers complete ready legacy rows. Receipts and errors scroll. | `go/view.rs:98–190`, `go.rs:137–145`, `core/repository.rs:436–451`, `go/view/awaiting.rs:89–97,159–217,255–285`, `backlog.rs:494–510` |
| D779–789,876–879 | §§36,39: PR #236 replaced the Show disclosure and separate Stalled section with Approved groups. Waiting on you links to actions, In hand expands, common blockers group, Stuck shows why. Withdrawal locks, Undo. PR #250: N stalled is a tooltip, not a link. Wire names unchanged. | `go/view/ledger.rs:14–108,150–193,205–208,253–319`, `core/stalled/ledger.rs:40–55,109–129`, `go/approved.rs:108–185`, `go/view.rs:149–190`, `view.rs:12,395–418`, `control.rs:148–159` |
| D803–812; P86–88,138–141 | §38: PR #187 added missing design evidence and verification. Pending and draft can be approved. PR #237 shortened Send back on local cards only. Retry depends on delivery. A request for a fix does not revoke approval. | `pulls/decision.rs:5–62`, `pulls/view/actions.rs:125–159,178–222,265–325`, `menu/popup.rs:133`, `machines/view/pull_cards.rs:168`, `core/pull/sent_back.rs:17–50,120–146` |
| D960–971 | §43: PR #245 replaced clicking the coordinator name with Focus. No coordinator and compact Start and Resume labels. | `connection.rs:164–202,243–310`, `connection/global.rs:106–133` |
| D979–982,1012 | §44: PR #244 uses project tabs and Projects. Space for the current tab, size-dependent pin priority, overflow by project. | `view/picker/shortcuts.rs:40–60,66–104,202–228,256–331` |
| D1029–1036 | §44: PR #246 replaced global oldest-first pull order. Approval actions, other actions, then waiting. Age, checkout and number break ties. Hover or focus holds existing positions while rows update. | `pulls/order.rs:22–79`, `pulls/view/actions.rs:59–95` |
| P161–166,189–193 | Actual stale-head CLI text and JSON vs original proposal. Approval stays local to the machine. | `cli/pull.rs:56–84,96–125,186–199`, `pulls.rs:470–531`, `machines/view/pull_cards.rs:168`, `pulls/view/actions.rs:265–273` |

## Other checks and gaps

- Checked the retained command families against `cli/catalog.rs:140–258,343–434,507–644,722–1023`, `cli/write.rs:114–135`, `cli/main.rs:107–145,153–241`, `cli/question/new.rs:31–85`, `cli/ages.rs:48–85` and `cli/pull.rs:56–125`. Checked graph state and documents in `core/graph.rs:50–155`, pickup and stalls in `go/pickup.rs:52–111,142–243` and `core/stalled.rs:27–72,137–230`.
- Retained views: repo requests `view/requests.rs:14–70`; question actions and history `questions/cards.rs:817–964`, `answered.rs:36–41,130–160,206–284`; steps `steps.rs:211–358,398–461,625–726`; map, batch and zoom `graph/map.rs:71–231`, `graph/batch.rs:148–227`, `graph/tests.rs:17–53`; Timeline `timeline/view.rs:165–240`; picker and navigation `view/picker.rs:77–96,213–232,409–452`, `input_tests/history.rs:92–166,188–283,343–367`; notifications `alerts.rs:148–165,214–277`.
- Product gap: W's original highlighted-scope design and slice 3 ask for the whole proposal before approval on New as well as legacy rows. Complete New rows do not render it. Incomplete New rows put answers after Keep. The ticket reader is the way to inspect scope. Flag for the coordinator if full inline scope is still required. No product change here.
- Other displaced promises: no fixed receipt/error area, persistent whole-Approved Show control, or separate Stalled section. The Board shows the slot wait, not the Work approvals instruction to set the build limit. The old proposal's detailed old/new head diagnostic is not the current CLI message. These differences are documented above, not changes to approval or dispatch policy.

## Review against eec288a

- Standards: no open findings. Checked the three-file diff, exact control names, ticket and PR attributions, links and whitespace. Corrected the selected-tab attribution to docket-jei using Git line history before committing.
- Spec: no open diff findings. Preserved decision numbers, question references, historical alternatives and the current form. Distinguished the date-ordered API from the grouped tab and the section count from the badge. Product gaps above are outside this docs build.
- Risk: no change to persistence, wire formats, public APIs, shared config or concurrency. A Python comparison against the base asserted the exact three paths, unchanged numbered entries, owner question IDs and code fences, and existing local Markdown targets. All three passed. No other files changed.

## Verification

`git diff eec288a...HEAD --check` passed. In the main checkout `docket check` returned valid, zero errors and 45 warnings (records and a claimed ticket). The commit hook also passed with warnings. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0. Rust test summaries including the guard invocation: 957 passed, 0 failed, 0 ignored. Timeout and offline messages appeared in passing fixtures.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (965 tests, 0 expectations)
Ran 10 tests in 0.259s
OK
Ran 3 tests in 0.000s
OK
```

## Not verified

No live window, external hooks, machine-to-machine delivery, live GitHub merge, platform installation, performance measurements or historical foreman differential run. Source and gate checks are not an independent end-to-end replay of every command, race, timing guarantee or original acceptance check. No browser checks or Try it apply. Remaining work: coordinator publication and any separate follow-up on the product gaps.
