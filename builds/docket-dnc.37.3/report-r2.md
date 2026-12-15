# docket-dnc.37.3 + .37.4 — Pull requests in Decisions

Try `target/debug/docket ui` in `docket-split`. Click the lower count on a repo button, then **Approve** on the intended row. The count opens that repo’s list directly, even from Focus tickets or narrow Tickets. Approval records assent; it does not merge. To reproduce the owner’s navigation without approving anything, open a pull request, change repos, and look under the small linked pin for the new list. [Owner size, same theme](evidence/r2-theme-owner-pin.png).

## Cause and change

Pull requests replaced the ticket screen and parked its selection. That path rendered two content-width tab bars above a centred full-window column. On a repo switch, the pin returned early instead of rendering the queue, printed the old body as text and blocked decision actions until dismissal.

Tickets now keeps its own screen throughout. Decisions uses the navigation table for Questions/Evidence and Pulls/PullReading, with independent selection and scroll handles. The split and narrow layout table is unchanged. `Switch` resets live decision targets and refreshes the destination pull list; the read-only pin is a sibling, not a replacement. Pull pins store only the linked number/title and origin. Question snapshots use rendered blocks with links disabled. Dismiss removes only the pin. `ui send pulls`, `select URL`, `close` and `ui state` exercise the pane; no wire schema change. README updated.

- `3f93932af951b0458ccd7fd4cc22a9916432dab0` — implementation and regressions
- `57b8e6626271e44738b34b94a984b5066162dcfa` — README

Clean branch `feat/docket-dnc.37.3-split-desk`, hooks passed. No push or PR.

## Verification

- Red on base: `missing Approve` after switching to beta; navigating Timeline lost PullReading. Both now pass. The pointer test opens alpha, changes to beta, approves beta with the pin still present, checks beta’s saved URL and alpha’s unchanged waiting count. A second red/green test clicks the repo count and Approve from narrow Tickets and wide Focus. Scroll tests cover list → Questions → list and card → Questions → card → list. Graph batch mark and undo ran alongside Pulls.
- A first layout pass moved Approve under a held pointer during failed refresh. Reused the status line for stale errors; the existing three-position press/refresh/release regression passes. Receipt, retry, screenshot viewer and missing-image tests passed. Only scratch fixtures; no live GitHub approval or owner repo edits.
- `scripts/gate.sh` exit 0, 123 window tests passed, 0 failed. `docket check` valid, `git diff --check c54a3b2...HEAD` clean. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (243 tests, 0 expectations)
Ran 10 tests in 0.472s
OK
```

## Capture critique

- Composition, major fixed: tab rules meet at the 65/35 divider and span the window. At 2536 the queue begins directly below Decisions. With only six tickets the Graph has open space around the centred nodes, not a detached column. Balance and rhythm pass.
- Affordance, major fixed: the prior reading is bounded, labelled and dismissible. Its link is distinct from the new rows’ solid approval buttons. At 1198 × 689 the pin and three fixture rows fit. At 860 long titles ellipsize in the list; the card wraps them. The inline counts clear both underlines even with two badges on narrow Decisions. Minor fixed: tightened secondary question button padding so Not now fits the action row at 1198. The count shortcut is documented; ordinary tabs remain visible when split.
- Live scratch windows on workspace 15 silent, isolated config/runtime, fake Harbor and Atlas repos and stub `gh`. Captures via `ui shot` after PID/repo checks. All scratch PIDs (226056, 287208, 311318) closed. Final Hyprland check: only 299349, runtime `/run/user/1000`, not the scratch runtime.

| Width | Captures |
| --- | --- |
| 1198 × 689 | [Board](evidence/r2-theme-owner-board.png) · [List](evidence/r2-theme-owner-list.png) · [Graph](evidence/r2-theme-owner-graph.png) · [Timeline](evidence/r2-theme-owner-timeline.png) · [card](evidence/r2-theme-owner-card.png) · [both open](evidence/r2-theme-both-open.png) · [pin](evidence/r2-theme-owner-pin.png) · [Questions](evidence/r2-theme-owner-questions.png) · [Focus](evidence/r2-theme-focus.png) |
| 2536 × 1392 | [Board](evidence/r2-theme-wide-board.png) · [List](evidence/r2-theme-wide-list.png) · [Graph](evidence/r2-theme-wide-graph.png) · [Timeline](evidence/r2-theme-wide-timeline.png) · [card](evidence/r2-theme-wide-card.png) · [pin](evidence/r2-theme-wide-pin.png) |
| 760 × 689 | [Tickets](evidence/r2-theme-narrow-board.png) · [Decisions](evidence/r2-theme-narrow-decisions.png) · [card](evidence/r2-theme-narrow-card.png) · [question pin](evidence/r2-theme-narrow-pin.png) |
| Default palette | [860 threshold](evidence/r2-threshold.png) · [1198 pin](evidence/r2-owner-pin.png) · [wide](evidence/r2-wide-board.png) · [narrow](evidence/r2-narrow-decisions.png) |

## Review against c54a3b2682a2b75465afc6fdfe14ca745a068c52

**Standards — ready.** No protected files, new dependencies, suppressions or guard changes. Kept layout and navigation machines, separated scroll/selection and used painted click targets. No findings.

**Spec — ready.** Both ticket acceptance lists covered. Live captures verify layout and navigation; approval writes and Graph controls verified in GPUI fixture tests. No findings. Out of scope: real owner assent, actual GitHub review or merge, deployment and publication.
