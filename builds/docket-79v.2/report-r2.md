# docket-79v.2 · Started from your message

## Integration update

Current head **`4704377d2248dcfba43c0fdfae1371518be0361b`** merges `de5541a` (#260 and #261). The only difference in `docs/specs/work-approval.md` against that tip is `## Started from your message` immediately before `## Refuse the write first` (+24, −0). Clean diff check and worktree. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 on this merge (`target/gate-de5541a.log`, 975 tests in text guard, 0 expectations). Main `docket check`: valid, 49 warnings, no errors. Publication waits for skills `sk-hgk`.

## Follow-up: Stop hook and stalled work

Pre-merge head **`60649834ac81a543f222d6b7a3b59baf33d7d8ce`** (four commits, clean). At eb563b3 the scratch CLI test reproduced `Some("stalled")` instead of `Some("waiting_for_undo")`. The stalled projection had ranked the ticket as ordinary work even while pickup was waiting. It now uses the same injected-time pickup check before slot ranking and preserves direct build evidence.

| Situation | `stalled --json` → `accounted.kind` at new head |
|---|---|
| First 30 s, otherwise idle | `waiting_for_undo` (also with Herdr unavailable) |
| After 30 s, unclaimed with free slot | `stalled` (with no free slot: `waiting_for_slot`) |
| Live build | `building` |
| Parked by Undo | No row, no kind |

`crates/docket-cli/tests/stalled.rs::request_wait_ready_building_and_undo` passed for the four cases plus full capacity. The waiting request leaves both free slots available to other work. `request_wait_is_not_a_stall_with_a_free_slot` passed in the offscreen window: the waiting ticket appears only in Started from your message, contributes zero to the footer stalled count (chip hidden at zero), and does not produce a Stuck group. No dotfiles hook was run or changed. No new JSON keys.

Final follow-up gate `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0, `target/gate-stalled.log`: advisories/bans/licenses/sources ok, lint floor ok, text guard ok (975 tests, 0 expectations), Python 10 + 3 OK. Main `docket check` valid, 47 existing warnings. `git diff --check eec288a...HEAD` clean.

## Initial build

Implemented Group on `feat/docket-79v.2-own-request`. Local commits `1d9056f` (filing, approval and pickup), `8b9c995` (window, evidence test and docs), `eb563b3b2d41c807b8d9f7eaf755f3ef8f917369` (review fixes). Merging `origin/feat/docket-dnc.37.3-split-desk` returned Already up to date at `eec288ad173d71fe8b76806ec5befa78499f0633`. Clean after the final gate. No push, PR, ticket change, child terminals, or live window. The only addition in `docs/specs/work-approval.md` is **## Started from your message**.

## Try it

From `~/dev/utils/docket-ownrequest`, run `target/debug/docket new --help`. For a trial without changing any real records, run:

```sh
DOCKET_REQUEST_SHOTS="$PWD/target/try-$(date +%s)" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test --locked -p docket-window --lib request_group
```

Open the four PNGs under the new `target/try-*` folder. The test seeds a temporary Git checkout, opens Work approvals, clicks Undo on docket-dnc.37.17 and records the result through `Request::Shot`. Expect a receipt, three quotes, one locked Undo and 26 other approvals. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test --locked -p docket-window --lib row_reflow` checks keyboard activation too. Native GPUI, no preview unit, database, browser URL, walkthrough or video.

After the dotfiles guard and owner-chat role ship, ask that chat directly for a small change. Check the quote and Starts in N s in Work approvals. Choose Undo and look for the ticket in Backlog. A forwarded task must still take the ordinary route.

## Evidence

`builds/docket-79v.2/evidence/own-request-658/{before,after}.png` and `builds/docket-79v.2/evidence/own-request-1198/{before,after}.png` in the main checkout. Verified 658×1420 and 1198×1420. The same day in both: six epics, 30 ordinary grants before, four message grants in place of four ordinary grants after, one undone. The before view uses the ordinary ledger with no message grants, not a separate binary. The after view uses real scratch history and the click handler. Long text wraps; the marker is the identity colour. Some fixture titles and line breaks differ from the picture. These older rows show the full slot as pictured; the new wait label applies only to the first 30 seconds.

### Lifecycle

| State | Event | Next / effect |
|---|---|---|
| Not filed | Valid File | Waiting / record quote, terminal, ID and UTC time, then publish grant |
| Waiting | Elapse at 30 seconds | Ready / allow normal pickup checks |
| Waiting or Ready | Running, claimed or unknown | Locked / refuse Undo |
| Waiting or Ready | Undo | Parked / remove direct grant, keep history, show receipt |
| Parked | Owner approves | OwnerApproved / fresh owner grant |

Other pairs refuse. `owner_request::tests::only_the_declared_edges` compares all 30 pairs with an independent seven-edge list. Build state is projected again on each reading. The injected-time test covers clock reversal, one nanosecond before the deadline and the deadline itself. Both CLI pickup and the window model apply this gate. `wake.rs::collect_ready` skips every state except Unclaimed; slot ranking also excludes the wait.

### Writers and persistence

Scratch CLI tests passed. Blank, duplicate, incomplete, epic and missing-Herdr forms failed. Ordinary new worked without Herdr. `update --owner-request`, `go` without owner and `triage mark-go` without owner failed. Body and label edits and a pasted quote did not grant approval; ticket frontmatter claiming `by: owner_request` was rejected. Changing an approved request into an epic failed. Title, body and label edits preserved the original history bytes. The writer checks for an existing ticket, mark or history under the shared lock. Neither import nor the legacy parser has a message-grant writer.

The write-once record is `docket/go/history/<id>` within the existing protected `docket/go` tree, not a new guard root. Missing history failed closed. Undo against a live build, unknown reading, stale claim or later approval failed. Undo under an approved epic parked the child, removed pickup and kept the record. Later approval was `owner`. Tab skipped the disabled row, Enter activated Undo, and hover/focus preserved both measured rows at both widths. Losing Herdr disabled Undo with the stated reason.

### JSON probes

Scratch `ready --go --json` (selected fields): `[{"id":"demo-dbq","go":{"by":"owner_request","at":"2026-12-16T17:51:13.933204691Z"},"pickup":"waiting_for_undo","pulls_checked":false}]`. `ready --go --unclaimed --json` returned `[]`. No quote or terminal in those JSON keys. The source is not a new Role.

Scratch `pull show --json`: `{"version":1,"pull":"https://github.com/example/demo/pull/42","head":null,"approved":false,"reason":"unconfigured"}`. `guard paths --json` returned exactly `checkout, config, data, data_root, git_common, owner_commands, owner_flags, owner_ui_send`. Guard contract test passed. No guard or pull policy changes.

## Review notes

Reviewed locally against eec288a, without subagents.

- Standards: separated the elapsed-time projection from live build state, used the existing writer lock, kit controls, colour and focus handling. Fixed lint failures without exceptions; no orphaned helpers or needless `crate::kit::` qualifications found.
- Spec: corrected the fixture split to 47%, verified the two widths, added unknown-state coverage. The quote and filer remain outside Git. No open blocking findings.
- Risk: found a reader receipt could restore the ticket without its mark. `reader_restore_after_a_request_is_a_separate_owner_grant` failed with missing field `go`, then passed after changing explicit reader restoration to a fresh owner grant rather than replaying the quote. Under-lock snapshot/hash checks and the claim check prevent stale withdrawal. The matching-history test failed closed when the record was removed. Existing consumers must understand `waiting_for_undo`; update readers before using the new store format. Old readers may reject the nested history directory or source.

## Not verified / external work

Dotfiles must restrict this form to a live `role=owner-chat` session in its own main checkout (skills `sk-rep`), reject coordinators, builds, other checkouts and unknown identity, and keep direct Go and owner actions blocked. Docket checks the terminal assertion, not identity or quotation honesty. No end-to-end guard enforcement, live coordinator notice delivery, live forge, power-loss simulation or installation tested. Only scratch stores and offscreen windows. No work left in this checkout for publication beyond coordinator integration.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 on the committed tree. Full local output: `target/gate-committed.log`. `git diff --check eec288a...HEAD` clean. Main checkout `docket check` valid, zero errors, 47 existing warnings about records and claims.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (973 tests, 0 expectations)
Ran 10 tests in 0.247s
OK
Ran 3 tests in 0.000s
OK
```
