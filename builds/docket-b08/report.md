# docket-b08 — Go pickup

Branch `feat/docket-b08-go-pickup-state`, clean at `5b451a7`. No push, PR, merge, install, or real approval changes. The runnable binary is `/home/rpmessner/dev/utils/docket-pickup/target/debug/docket`.

## What changed

Go keeps unmarked work first. Owner holds add to the Go count and appear under **Approved, waiting on you** with the instruction. Other approved ready work and live builds appear under **Approved**. `ui state` exposes `pickup_by_repo`. First matching rule wins:

| Evidence | Pickup |
| --- | --- |
| Live build label (existing in-progress fallback if Herdr unavailable) | building |
| Ticket or re-scope hold | held |
| Owner hold, open linked owner question, or open pull naming the ticket on its branch | waiting on you |
| Otherwise | unclaimed |

The only new stored steering is `<git common dir>/docket/hold/<id>`. Holds use the shared lock and atomic publisher and never change Go. Main-checkout refresh retires expired statements after comparing the current hold under lock. Missing tickets warn only on main. The window suppresses wakes during holds, open questions and branch pulls, then sends once on return to unclaimed. It keeps the existing receipt and retry machines. A failed question read does not count as an answer. Warnings use `unclaimed_minutes` (default 10), the repo `!`, and receipt details in Go. A startup baseline has no historical receipt; the row says so rather than claiming delivery.

As agreed with t1, `ready --go` keeps excluding running builds. JSON adds `pickup`, any `hold`, and `pulls_checked: false`. The CLI never calls GitHub. `--unclaimed` can therefore include a ticket with an open pull; use the window or check the branch before dispatch. README, help and decision 33a describe this distinction.

## Try it

Open `/tmp/b08final/pk-658.png` and `/tmp/b08final/pk-1198.png` (GPUI headless shots at the requested logical widths, 2× scale). Both show the four states, one owner step, and the time t99 was told. To reproduce from this worktree:

```sh
DOCKET_PICKUP_SHOTS=$(mktemp -d) cargo test -p docket-window --locked pickup_rows
cargo test -p docket-window --locked pickup_
cargo test --locked -p docket-cli -p docket-core --test pickup
```

From a Herdr terminal in a scratch checkout with an already-approved ready ticket, run `docket hold ID --reason 'Try Tab in the list' --waits-on owner`, `docket hold --list --json`, then `docket ready --go --json`. Expect `waiting_on_you` and no match in `ready --go --unclaimed`. `docket release ID` restores `unclaimed` if nothing else waits. Omit `--waits-on` for re-scope or give an open ticket ID from a configured repo. Closing that target expires the hold on refresh.

## Skills follow-up for coordinator

For every ready ID on every wake, re-read the current queue, live labels, capacity, questions and branch pulls. For each still-unclaimed ready approval, start a ticket-labelled build or record a reasoned hold **in the same turn**. Use `--waits-on owner` with a concrete instruction, `--waits-on <id>` for a ticket, or omit it for re-scope. Release manual holds as soon as the condition ends. Reconcile after answers, reopens and pull outcomes. Do not infer permission from the wake or redispatch an open pull just because CLI pickup is unclaimed. Docket never launches a build. No skills edits here.

## Review and evidence

- Standards: reviewed against `4add94ef3bad8c989f79da128aeeeb8cd10f4022`. Pure ordered pickup table, existing receipt FSM, no protected configuration or lint changes. `git diff --check` clean.
- Spec: tested precedence, cross-repo expiry, shared worktrees, owner count, all four rendered states and opening a title, threshold boundary and clear, suppression and one new ready notice after release, question answer and pull closure. A failed question read reproduced an extra notice during review; fixed and regression tested. A live build stays visible after a new blocker removes its ready edge.
- Risk: reads are snapshots. With GitHub unavailable the window retains any previous listing; a first failed read cannot establish which pulls exist. Receipts do not survive a window restart. Tests used scratch Git repos, stubbed wake delivery and pull listings, and the actual headless renderer. No live coordinator paste, GitHub operation, native desktop interaction or ten-minute wall-clock wait was exercised. No scratch windows opened; `hyprctl clients` showed only PID 415496 with normal runtime `/run/user/1000`, untouched.
- `scripts/gate.sh` exited 0 (`/tmp/b08gate4`), including 171 window tests. Built binary `check` valid with the pre-existing stale closed mark warning for docket-b1n. Gate tail:

```text
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

text guard ok (303 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.275s

OK
```

Commits: `368c1d7` ticket, `8d1abba` core/CLI, `793b8e7` Go/wire/wakes, `e7373aa` review fixes and threshold tests, `5b451a7` docs.

## Hook refusal

Exact refused shell command:

```sh
rg '^0$' /tmp/b08gate4.status && docket check && git diff --check && git add crates/docket-window/src && git commit -m 'Keep live builds visible and suppress ready notices on failed question reads' && git add README.md docs/specs/docket.md && git commit -m 'Document pickup precedence, holds and the offline CLI boundary'; git status -sb; git log --oneline 4add94ef..HEAD; git diff --check 4add94ef...HEAD; rg '171 passed|pickup_|flag_only_after|cross_repo_hold' /tmp/b08gate4; cargo build --locked -p docket-cli 2>&1 | tail -8
```

`BLOCKED: Cannot verify docket lint approval. Check the index and configuration.` The hook directed separate staging and plain commits. After t1 confirmed, each standalone `git add` and standalone `git commit` passed normally.
