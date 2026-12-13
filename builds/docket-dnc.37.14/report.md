# docket-dnc.37.14 — Backlog

Built on `feat/docket-dnc.37.14-backlog` in `/home/rpmessner/dev/utils/docket-backlog`. Clean worktree. No push, PR, merge or installation. The ticket file is in the first commit; the coordinator owns acceptance and closure.

## Try it

Use `target/debug/docket` from this worktree, not the installed binary. Here's a disposable CLI example:

```sh
bin=/home/rpmessner/dev/utils/docket-backlog/target/debug/docket
scratch=$(mktemp -d)
(
  cd "$scratch" || exit 1
  git init -q
  "$bin" init --prefix demo
  "$bin" new 'Save reading lists for offline use'
  id=$("$bin" ls --json | jq -r '.[0].id')
  "$bin" triage "$id" park --owner --reason 'Wait for sync'
  "$bin" triage --backlog --json
  "$bin" ready --unmarked --json
  "$bin" triage "$id" bring-back --owner
  "$bin" ready --unmarked --json
)
```

Expect a dated Backlog entry and no Go row until Bring back. In a fixture window, choose **Go → Backlog**, enter a reason and press Enter. The ticket leaves the Board and Go. Open **Tickets → Backlog** and click the title, then Close. **Mark go** reopens and approves; **Undo** puts the ticket back and removes the new mark. Or try **Bring back** and **Close as stale** (requires confirmation). Timeline uses the same inline field. Escape cancels.

## Standards

Reviewed against `fe937dd5061a5f47bdc7c907147437e74f3622e7`. No protected changes, new dependencies or lint suppressions. Navigation uses the existing desk and finder machines. The row table returns effects; it includes Confirming for the existing two-click stale closure. Review moved Park and Confirm guards into the table, with a TABLE test. GPUI tests use named hits, not pixel coordinates. All commits passed hooks.

## Spec

The fifth ticket tab lists the selected checkout's parked tickets with title, ID, epic if any, date and optional reason. It alone shows the count. `ui state` includes `backlog` (ordered IDs) and `backlog_by_repo` (counts), keyed by checkout. `ui send backlog` selects the tab. The stored and JSON status remains `deferred`. Dated legacy owner notes work; undated tickets sort last and ties use natural ID order. No record migration. Not now hiding, checks, cleanup, watch and Go controls are gone. Obsolete files are ignored, not deleted. Question set-aside is unrelated and unchanged. README and decisions 33–34 updated.

Rendered pointer tests cover Go parking with and without reason, Escape, Enter, Timeline Park and Undo, per-repo state, absence from Ready, Go and Board, title/Close, approval with combined Undo, Bring back, stale confirmation and an unseen edit. The full round trip ran at 658, 1198 and 1800. CLI tests cover owner refusal, list, reason, stored status and reopening.

## Risk

Two review findings fixed with failing tests first: note-like text outside `## Notes` could replace the reason; a changed ticket could be approved from an outdated Backlog row. Now the shared notes parser limits the section and the window's reviewed ticket is checked under the store lock. Mark go and Undo hold the shared writer lock, compensate for mark I/O failures, and guard ticket bytes and any new approval timestamp. Existing marks are not granted anew. As with other triage, ticket edits are uncommitted.

Coordinator clarification: write the selected checkout just like Timeline, including linked worktrees. Candidate for later policy review: should linked checkouts refuse or redirect record edits? No new refusal or routing here.

Not verified: live desktop interaction, live coordinator delivery, crash/power failure between file writes or injected rollback failures. Headless GPUI and isolated recording hc fixtures only. No desktop window opened; final Hyprland check found only unrelated PID 80325 in `/run/user/1000`.

## Captures

Fixture repos, GPUI headless at 2×; temporary capture code removed. Captured before final nonvisual confirmation and stale-write guards.

| Width | Backlog | Empty | Field | Go |
| --- | --- | --- | --- | --- |
| 658 | [rows](evidence/bl-658-rows.png) | [empty](evidence/bl-658-empty.png) | [reason](evidence/bl-658-reason.png) | [Go](evidence/bl-658-go.png) |
| 1198 | [rows](evidence/bl-1198-rows.png) | [empty](evidence/bl-1198-empty.png) | [reason](evidence/bl-1198-reason.png) | [Go](evidence/bl-1198-go.png) |
| 1800 | [rows](evidence/bl-1800-rows.png) | [empty](evidence/bl-1800-empty.png) | [reason](evidence/bl-1800-reason.png) | [Go](evidence/bl-1800-go.png) |

## Commits and verification

- `eaef0c2c2696a8c639cfd89a2564ed30fde8969a` record, owner CLI and locked approval Undo
- `30c1dbc64a07817c3ec76a987d9ba6edcfa8b617` dated Notes parser and ordering
- `143818ab524e9fc79ad72ad6d02bdae9b4d6fdad` finder, parking UI, wire, docs and rendered tests
- `ad4a605d52f650f9aeeaa1d8a504b8c66014995d` explicit row guards and stale review protection

`scripts/gate.sh` exit 0 (`target/gate-final.log`, 160 window tests). `cargo build -p docket-cli --locked` passed. `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket"` passed 26 tests. Installed and built `docket check` both valid; `git diff --check` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (290 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.295s

OK
```
