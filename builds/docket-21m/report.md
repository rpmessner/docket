# docket-21m — Connected machine layout

Branch `feat/docket-21m-far-layout` in `~/dev/utils/docket-farlayout`, clean at `86a55a3b97ed3b71dbeeeb402e60930f0a3f488c`. Base `7610092cadc20649669ce9eaf7d1f13ebfbe4db0`. No push, PR, merge or ticket changes.

- `7cd59ed0bcc2c4306c7dcc42586a2aced43ea2f4` shares Local’s desk frames, 860px breakpoint, draggable divider, Show/Hide decisions, measured decision strip, Board and List controls. A wide machine reads its existing ticket snapshot even when Decisions is active. The ticket reader occupies the right pane. Narrow windows switch between Tickets and Decisions.
- `86a55a3b97ed3b71dbeeeb402e60930f0a3f488c` shares lane headings, adds the Backlog count and disabled Epic map, and keeps confirmations in their originating pane. No new remote operations.

## Evidence

`~/dev/utils/docket/builds/docket-21m/evidence/manifest.json`: 22 entries, each with `before`, `after` and `local` paths relative to the manifest. All 66 files verified byte-for-byte against the source PNGs and checked for matching 658×1200 or 1198×1200 dimensions. Board, List, Graph, Timeline (triage), Backlog, reader, Questions, Your steps, Pull requests, Work approvals and limits. Before is the base rendering with the capture fixture added, after and Local are the final rendering. All are `Request::Shot`, synthetic docket/timetable projects only. The fixture’s example pull, live builds, ages, coordinator and receipt are far-only data, not a mirrored live service.

Composition review on the pairs: balance and grouping pass — both widths use the same pane order, outer frames, split and tab groups. Rhythm: adjacent lane count and title ran together; fixed with Local’s tinted lane headings. Whitespace: the disabled-tab explanation wrapped at the default split; shortened to one line. The extra machine status and scope lines intentionally move the desk down. Brand lens skipped; this was a layout comparison.

## Remaining differences from Local

- The selected machine, freshness, Refresh/Retry, “Actions apply to NAME only.” and named receipts identify the source and destination. The remote coordinator and Focus/Start controls stay above the decision cards. Remote setup, errors, picker, history and All projects selection remain machine-specific; work and steps still require a specific project. A watched project without a ticket checkout does not get a split ticket pane.
- Inbox and Answered are disabled with a shared explanation: no corresponding remote feeds. Pull approval is visibly disabled; send-back is still conditional on the existing remote capability. Keep in Backlog retains its disabled explanation. No new chat launch, pull wake, owner-request undo, finished-epic write or other cross-machine action.
- The ticket snapshot is not a local Repository. Board uses lanes rather than the local Epic map overview; Epic map is disabled. Graph shows dependency columns rather than the interactive local canvas; map, paging and zoom are disabled with a reason. There are no local checkout context menus or graph batch actions. Board and List filters operate on snapshot rows; List uses compact rows and effective idle days for Last change. The remote search field remains available across finders. The reader keeps remote document links, plain text and Back to list rather than local file actions and bookends. Timeline uses the shared triage view for a capable selected project; older and combined reads keep the snapshot fallback. Backlog rows use the available remote actions. These are layout comparisons, not pixel-identical content or full feature parity.
- Counts, alert chips, build indicators, approval grouping, pull cards and empty-state copy reflect the available far data, not Local’s Git, GitHub or Herdr state. The two machines retain independent page selections; the shared divider uses the window’s saved width.

## Review notes

Reviewed both commits against the pinned base in this session. Standards: replaced independent layout flags with the existing desk state machine and reused shared components. No lint exceptions. Spec: fixed hidden local-only tabs and pull approval, restored Board/List controls and checked the narrow and split reader paths. Risk: fixed shared scroll handles and a potential double mount of a Timeline confirmation when Work approvals shows the same ticket. `far_timeline_tools` now activates the opposite pane and checks Cancel stays left of the divider before checking the close request. `split_far_desk_keeps_machine_controls_isolated` exercises both pane edges, disabled Inbox, hide/show, reader and return to approvals. Snapshot freshness is checked while both panes are visible. No wire/schema or public API changes. No open Critical or Important review findings for the desk layout. Live SSH, an actual second machine, GitHub operations and hardware rendering were not tested. Integration branch advanced during the build; retest after integration.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 after review fixes. Window: `602 passed; 0 failed`. `text guard ok (1015 tests, 0 expectations)`. Python: `Ran 10 tests ... OK`, `Ran 20 tests ... OK`. Full output: `~/dev/utils/docket-farlayout/.pi/final-gate.log`. The missing-evidence and missing-recommendation messages were CLI fixture output. Focused machine tests: 18 passed. `git diff --check` clean. Main-checkout `docket check`: valid, no errors; existing ticket warnings. Scratch terminal `t2cq` finished normally, exit 0. No agents or scratch windows started. The evidence copy used literal paths after the guard rejected computed write destinations.

## Try it

Native GPUI window; no browser unit, owner, URL, database, walkthrough JSON, recording or video applies. No live preview was left running. From `~/dev/utils/docket-farlayout`:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_LAYOUT_SHOTS="$shots" cargo test --locked -p docket-window --lib studio_layout
printf '%s\n' "$shots"
```

The test seeds disposable projects and writes 44 Local/far PNGs. Compare `far-go-1198.png` with `local-go-1198.png` for the two panes and `far-go-658.png` with `local-go-658.png` for the switcher. In the installed window after integration, select a connected machine and a project, drag the divider, hide/show Decisions, then open a List ticket and switch back to Work approvals. At 658 use Tickets and Decisions instead. No remote write needed.
