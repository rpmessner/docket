# docket-dnc.37.4 — Split desk audit

**Pull requests and approval were already delivered. Two ticket views lost their place.** On 43c2a1b9, Graph → List → Graph reset 110% zoom to 100% and changed the pan. Timeline → Board → Timeline jumped from −90 px to 0. Both rendered regressions pass after the fix.

## Try it

From `docket-pane-pulls` run `target/debug/docket ui` (rebuilt). Select an epic and zoom Graph. Open a pull on the right, switch the left to Timeline and scroll down. Alternate Graph and Timeline: each returns where you left it and the pull stays open. Click the already selected ticket tab to reset that view. Switch Questions → Pull requests, then Focus tickets → Show decisions. Below 860 px use Tickets → Decisions. The pull returns. No approval needed.

## Acceptance and review against 43c2a1b9

1. **Decision views: passed on base.** Rendered clicks on the question badge, Pull requests, a row and Questions restore the selected question and pull card. `ui send pulls` already selects Decisions → Pull requests, `ui state` reports `decisions` independently from `tickets`. Checkout-local restoration remains; no cross-repo pins. Existing `repo_switch_approves_only_destination_and_restores_scrolled_pull` covers it.
2. **Position and selection: fixed.** `decision_places_survive_reload_and_hidden_panes` passed before and after at 520, 658 and 1198 logical px. It checks question ID and offset, a scrolled card, changing ticket tabs with Decisions hidden, real model reload, Focus or narrow toggle, and return. Existing `pull_list_and_card_scroll_survive_switching_decision_tabs` covers list offset and reader return. The new Graph and Timeline tests cover the failures above and a second epic selected by arrow click across reload while List is visible.
3. **Approve and receipt: passed on base.** Fixture clicks wrote the expected accepted confirmation for demo/alpha #7, removed Approve and showed “Approved ✓ · no coordinator to tell”. Five existing send-back tests also passed, including delivery and failure cases. No live GitHub calls or owner actions.

**Standards:** state-machine-skeleton: no new modes or transitions. The existing navigation table still clears the reader. The adapter parks Graph’s epic ID with its viewport, drops the cached diagram and restores by ID; targeted Graph navigation wins. Timeline retains its scroll handle and resting range, not an in-progress gesture. Same-tab resets stay intact. No changes to decision code, wire, protected files or shared owner store. README and decision 40 record the behavior change. `git diff --check` clean.

## Captures and affordance critique

Headless GPUI with made-up data; no desktop window launched. [Before](evidence/before/) and [after](evidence/after/) contain `{520,658,1198}-{list,card,receipt}.png`. Compare [Graph before](evidence/before/1198-graph-return.png) / [after](evidence/after/1198-graph-return.png) and [Timeline before](evidence/before/1198-timeline-return.png) / [after](evidence/after/1198-timeline-return.png). `evidence/after/watch-{before,after}-{658,1198}.png` shows Send back and its receipt.

Clickability, active state, action clarity and discoverability pass in the reviewed fixtures. The linked number/title sits above status and branch, then ticket and action or receipt. The tab underline stays distinct from the filled action. No clipped status or button. No visual changes needed. The position jumps shown above were the two findings, both fixed.

## Verification and commits

`RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 (t1dm); all 251 window tests passed. A prior unconstrained window run hit `ExecutableFileBusy` in the coordinator fixture; four threads passed both standalone and in the workspace. `docket check` valid, existing stale Go warning on closed docket-b1n. Clean branch, hooks passed, no push.

```
advisories ok, bans ok, licenses ok, sources ok
crates/docket-platform/tests/boundary.rs: OK
text guard ok (415 tests, 0 expectations)
Ran 10 tests in 0.244s
OK
```

- `2abc2a3` initial supplied legacy ticket line; `596ff18` restored base per coordinator after the round-trip failure. No net ticket diff.
- `bc2388f` viewport fixes and four rendered tests
- `7fe1ff7` README and decision 40
