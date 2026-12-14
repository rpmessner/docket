# docket-ghb round 2 — Your steps

Owner choice A (`docket-q-351032bf3c85f255`) is now permanent. `feat/docket-ghb-owner-steps` is clean at `6700047`. No push or PR. `scripts/gate.sh` exited 0.

## Try it

In a scratch repo configured for the window, from a Herdr terminal:

```sh
docket step create 'Attach the backup drive' --then 'I will verify the archive' --copy 'just backup'
docket step list --json
```

The repo count opens **Your steps**, between Questions and Pull requests. Copy briefly says Copied. Cannot do opens an inline one-line editor; Cancel leaves the record open. An owner response removes the open count and leaves a notice receipt. Show done lists outcomes newest first with dates in local time. The tab remains when empty. A legacy owner hold appears here without migration; in Go, **Approved → View step** opens it first and highlights it. The ticket stays “waiting on you” without adding to the Go count. No preview switch, section or inbox layout remains. README and `docs/specs/docket.md` cover commands, roles, tracking and delivery.

## Renders and critique

All eight reviewed. Files beside this report at `/home/rpmessner/dev/utils/docket/builds/docket-ghb/`:

| State | 658 | 1198 |
|---|---|---|
| Six requests including an owner hold | [list](steps-final-list-658.png) | [list](steps-final-list-1198.png) |
| Cannot do with typed reason | [reason](steps-final-reason-658.png) | [reason](steps-final-reason-1198.png) |
| No open steps | [empty](steps-final-empty-658.png) | [empty](steps-final-empty-1198.png) |
| Show done expanded | [done](steps-final-done-658.png) | [done](steps-final-done-1198.png) |

Information density: the instructions and Then lines scan separately; Copy shares the action row at 658 and sits above it in the narrower split pane. The reason editor replaces the row's actions, not the whole list. Empty has no zero badges. History prioritizes date and outcome, truncating long instructions to keep one line. Minor issue fixed: a bare “Done · Delivered” didn't identify the ticket; linked receipts now include the ID. Major issue fixed: at the minimum 300px pane, the extra tab wrapped Pull requests. Compact spacing and type keep all four labels and badges on one line; tested at 860. No remaining priority or disclosure issue in these renders.

## Evidence and risk

- Merged `feat/docket-dnc.37.3-split-desk` (`4027328`) first, including docket-btb. Each attempt rereads config and runs its resolver. `unconfigured_repo_keeps_outcome_without_pasting` passed with a reachable global fallback and no listed repo.
- The window validates the reviewed record under the writer lock, publishes once, then sends a pointer. The existing wake receipt machine and backoff retry confirmed refusals after 1, 2 and 4 seconds. Uncertain delivery never retries. Failure leaves the outcome in history. No coordinator address is stored in a step.
- `cargo test -p docket-window --locked --lib 'wake::steps::'`: 3 passed. Headless GPUI hitboxes, focus and text input, copy and clipboard readback, completion, cancellation, counts, hold link, disclosure, retry/delivery/failure/uncertainty. To reproduce captures, set `DOCKET_STEP_SHOTS` to a new absolute directory before that command; the renderer writes 2× PNGs. Attached copies use logical dimensions.
- No live owner actions or live coordinator sends in tests. The clipboard was GPUI's headless clipboard; hc was a recording stub. No native scratch window launched. The sole docket client checked at handoff was PID 1508034 with ordinary runtime `/run/user/1000`.
- `git diff --check` clean. `docket check` valid; existing stale mark on closed docket-b1n untouched. Gate tail:

```text
test tests::platform_names_stay_in_platform ... ok
text guard ok (327 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.292s

OK
```

## Commits

- `fb2fb01b92457ec03d7f1e4663bc2a1251c196a3` merge split desk and configured-only routing
- `835d7c7228deff6a0e0827dbb19eeaaf559d7c8d` separate publication and delivery
- `37744d016d8d0d743ced7547d39d897903690cf2` permanent tab, history, hold links, receipts and rendered tests
- `6700047d325be5cd8cc6c28dd34d7dd0b101576a` README and spec
