# docket-dnc.38 — questions and owner steps in the clone store

Branch `feat/docket-dnc.38-owner-records`, base `43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6`. Clean worktree. Restored the ticket’s uncommitted Go field to base as directed. No push, PR, real migration, live window or change to the old report.

- `06c4222bb0e63ed112b50c4f8b6a2057d881cc4f` core, CLI, window watches, tests and CLI guidance
- `a5ca210defa513234a6507c09db7e26d3d4fdaaf` decision 42, README, AGENTS

**Gate passed. External policy comparison failed.** Do not take the Rust checks as a passing external merge guard test. See Risk below.

## Does Go still write a ticket on the base?

No for direct Go, clear, Mark all go and Go Undo. Base CLI `go test-1 --owner` created `.git/docket/go/test-1`, `git status --short` was empty and fast-forward `477629d..a3da2b7` replaced the ticket without losing Go. Base `commands.py` passed all 30 cases, including legacy migration and no `go:` in a changed ticket. The unmodified base GPUI tests `go_tab_reads_and_marks_in_the_selected_checkout`, `drawer_go_click_updates_queue_and_logs_both_directions` and `wake::graph_batch` passed. Drawer calls `edit_go`; Go pane and graph use `mark_waiting`/batch. Both write only the shared store. Added a byte comparison on all four tickets around the graph action, green. **Mark go from Backlog is different**: it writes the ticket to reopen it, not to add a `go:` field. Existing modified files with `go:` are consistent with legacy writers or an older running binary. I cannot date them or identify the running writer from this test. Do not discard them.

## Inventory and precedence

`<git common dir>/docket/` is shared by all worktrees. No XDG path mapping, history, sync or automatic backup. Deleting the clone loses these records. One source per ID: local first, only absence falls back to the main checkout. Bad local records fail with a path; a local reopen shadows a tracked acceptance. No ticket format, transition, approval predicate or existing JSON changes.

- `questions/<id>.md`: now the whole record, formerly main `questions/`. Agent ask, evidence and withdrawal; owner answer, set aside, evidence request, reopen and ticket-repo pull approval, including history. One file avoids combining a different version of the ask with an answer. No coordinator copying.
- `steps/<id>.json`: now the whole request, formerly main `steps/`. Agent create/withdraw, owner Done (with optional result) or Cannot do (reason), including outcomes of synthetic owner-hold steps. Same main-only restriction on resolving hold steps.
- Unchanged `go/<ticket-id>` (owner), `migrated/<ticket-id>` (legacy suppression), `hold/<ticket-id>` (coordinator create/release; owner step resolution and expiry retire holds), `build-limit` (owner). Existing Go migration is separate. Global limits, repo registration and preferences remain user config, watched-only approvals and sent-back receipts stay in existing user storage. Notifications/resends do not edit tickets.
- Remaining tracked window actions, all in the selected checkout’s `tickets/<id>.md`: Park/Backlog writes the deferred status and dated owner Backlog note with optional reason; Bring back reopens; Mark go from Backlog reopens and grants **locally**; Still wanted adds a dated owner note; Close stale writes closed status, date and reason `stale`. Triage Undo restores the prior ticket bytes with stale checks and undoes any matching local grant. Agents also write ticket lifecycle and notes via ordinary ticket commands. These changes can still block fast-forward by design. Proposal: after the Undo window, have the coordinator review the exact ticket diff, stage only those hunks on a feature branch and publish via the normal PR flow. Never auto-commit unrelated edits or publish a Go field.

## Upgrade after integration — coordinator/owner only

Pause old writers; install the integrated CLI and restart the window on the same version. In each main checkout, before replacing any legacy files, run:

```sh
git status --short
docket question ls --json
docket step list --all --json
docket ready --go --json
docket copy-records
docket copy-records  # [] when piped, zero copies on terminal
docket question ls --json
docket step list --all --json
docket check
git status --short
```

Compare before/after and verify any consequential answer with `docket question show ID --json` in the answering clone. `copy-records` validates and copies missing files, never replaces local records and never removes originals. A failed partial run is retryable. For existing legacy `go:` fields **the owner** should run `docket go --migrate --owner` in that main checkout before any field cleanup, then compare `docket ready --go --json` and `docket show ID --json`. Do not run old clients against migrated repos: legacy approvals may now be stale. Follow-ups: remove legacy files/fields in reviewed PRs only after backup and verification; plan backup, second-machine sharing and stale legacy approval retirement. No real migration run here.

## Review and evidence

**Standards.** Reviewed against the base. `repository/store/records.rs` owns selection, validation for copy/check and watch paths. Both writers take the main checkout write lock, also taken by copy. Existing temp-file sync, recheck and atomic publish/no-clobber protect writes. No lint or protected changes. Both commit hooks passed. `docket check --all` valid with the skills checkout configured for `sk-s2q` in scratch config; pre-existing stale Go warning for closed `docket-b1n`, untouched.

**Spec.** Red on checkout writes first. In `/tmp/d38r2/repo` with isolated config/data/runtime, status empty after Go, answer, step completion and hold, followed respectively by successful fast-forwards to `a3da2b7`, `0e0d5ef`, `cfd6313`, `956ff40`, each changing the same ticket. `/tmp/d38r2/next` saw Go, held pickup, answer `accept` and step result `OK`; check valid. Later created a separate legacy fixture with the base, saw its acceptance from the linked checkout, copied once and got `[]` on repeat. The old untracked fixture remained untouched. Tests cover competing answers, stale cards, corrupt local approval over valid legacy, dangling ticket references, copied legacy steps and questions, both read paths and notification ordering. Both base and updated CLI passed 30 Python command tests. No desktop windows opened.

**Risk.** The portable Rust approval closure and CLI show/list tests passed. `.agents/skills/verify-merge/verify-merge.py` against the local dotfiles and skills policies reported **573 discrepancies** (437 file sets and 136 commands, `/tmp/d38r2/merge`). The script invokes `merge-approval.py` as a standalone process; the installed file now defines a checker loaded by the wrapper, and explicit URLs require configured GitHub-origin resolution absent from the generated fixtures. The Python invocation allowed cases the wrapper/Pi denied. A separate scratch wrapper probe with matching config and origin returned `BLOCKED: Cannot parse command` even for the literal fixture URL. Only simulated command text was provided, no merge attempted. Reported to t1, no workaround or other-repo edits. Follow up with hook/skill owners before relying on that comparison. The current policy reads `docket question ls --json`, not files. Direct file readers found here were checkout-existence shortcuts in CLI check/pickup and window watches, plus test fixtures including the external verifier. Runtime shortcuts/watches updated; legacy fixtures still supported.

`scripts/gate.sh` exit 0 (`/tmp/d38r2/gate7`, `result7`), scratch XDG, empty-list hc stub on PATH, `RUST_TEST_THREADS=6` after a parallel executable-busy failure. All 247 window tests passed. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (414 tests, 0 expectations)
Ran 10 tests in 0.502s
OK
```
