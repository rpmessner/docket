# docket-4bo.16 — Same, marked

`feat/docket-4bo.16-far-go` at `0132f71269e852f3b9d9bd7593522822f0fba2f7` in `~/dev/utils/docket-fargo`. Merged integration through `ffc90d65f709dd388162449353bdc813af9bd00b` (#275). Clean worktree. No push, PR, installation, ticket change or live-machine trial.

## What changed

The selected machine supplies the proposals, grants, ready sets, approved-work groups, holds, builds, limits and Timeline data. The window uses the shared proposal, reader, limit and triage controls. The machine strip says “Actions apply to NAME only.” Receipts name the machine. Choose a project before acting. An older snapshot without the new inputs is not a local checkout.

- `mark_go` approves a ticket, reopens deferred work as needed and can give inherited work its own grant. `batch_go` checks the exact ready or epic membership; selected batches check every ID. Approve all ready previews the IDs before Confirm. Cancel sends nothing. Incomplete proposals, changed membership, duplicates, active builds and unreadable build evidence guard writes.
- `clear_go` requires a direct grant. `park_ticket` takes an optional one-line reason and uses withdrawal for approved work. `bring_back` can leave a ticket in Backlog without an approved epic, as locally. `still_wanted` and `close_stale` use the triage writer. Open children prevent stale close.
- `undo` checks the original project, target, receipt, post-version, bytes and grant times. Only this window offers its eligible batch and triage receipts. Direct withdrawal, separate grants and limit changes have no Undo. A lost work reply goes through lookup. An absent work request on a complete read is retired under its ID lock, not sent again.
- `set_limit` checks the old repo or machine setting under lock. The global project is null. Zero pauses, Clear unsets, and unknown counts do not mean zero.
- The open window observes approved ready intervals separately from approval previews. A complete second read settles new work. The far `notify` command rechecks queue membership, capacity, linked waits, live builds and coordinator before a guarded paste. It shares the durable action ID book but not the owner executor. Ready desktop alerts here name the machine and respect notification settings. Delivery is separate from publication; an uncertain paste is not repeated.

Keep in Backlog is disabled with the shared explanation. No finished-epic close, owner-request Undo or pull approval. Per t1fx, merged/closed pull wake observations and GitHub outcome checks are **docket-4bo.17**; the notify operation match currently accepts only ready. The rest of the far layout remains docket-21m.

## Evidence

`~/dev/utils/docket/builds/docket-4bo.16/evidence/manifest.json` lists six pairs of `Request::Shot` PNGs. The pairs have matching dimensions: Go 658×1221 and 1198×1084; limits 658×993 and 1198×930; triage 658×1041 and 1198×997. Verified the twelve copies byte-for-byte and inspected the rendered views.

Before: detached `8cc5b27` in `.pi/before`, fixture only, then removed. Used the made-up `studio_mac` data from `f5de85da57a9f51a31535b609ae348890d8dbf46`, not its throwaway views. That commit is not an ancestor. After: `input_tests::machines::studio::studio_views` in the product branch, using disposable data, a simulated confirmed receipt and real pointer movement. To recapture, set `DOCKET_STUDIO_SHOTS` to an empty absolute directory and run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test --locked -p docket-window --lib studio_views`.

Differences from the design round: the surrounding far navigation, coordinator and counts use the current product rather than the prototype. The before Timeline is at rest; the old view has no hover tools. After uses the shared Timeline with the first row hovered. The studio fixture supplies example ages, build labels and approval data, not a live GitHub/Herdr ledger. The full-read stalled classification is checked separately in the fake CLI test. These are rendered comparisons, not pixel-identical golden assertions.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited **0** at `0132f71` (`.pi/gate-r3-final.log`). Formatting, workspace clippy, workspace tests including **598 window tests** and **20 remote integration tests**, cargo-deny, lint floor (68 entries, 6 crates), boundary, text guard (1006 tests, 0 expectations) and Python suites (10 and 14) passed. Main-checkout `docket check`: valid, 0 errors, 87 warnings. `git diff --check` passed.

Focused checks included the six studio views, shared row reflow and Tab sequences at both widths, preview/Cancel/Confirm and lookup/Undo, limits, reader separate approval and Timeline confirmation. The fake command tests exercised refusal, duplicate IDs, replaced grant times, changed bytes, unknown builds, owner/notify isolation and a single guarded paste across duplicate delivery plus withdrawal. No scratch terminals or live windows were launched. No Python 3.9 check.

## Review notes

Reviewed against `75fe1c4d00e4e142cb0870549e49fe04338ab02a` and checked the product diff against the merged integration tip. Core `dc5f742`, `136b918`; window `3190cf4`, `a4654d1`, `b3f468c`; ready notices `fa8f687`; keyboard/receipts `4cd406c`; ledger `5c3ffba`; feedback and typed errors `d692c1b`.

- **Standards:** shared the existing locked writers and presentation controls. The first full gate caught an erased recheck error; replaced it with typed I/O errors and reran the gate. No guard or lint exceptions. With t1fx authorization after #270, `crates/docket-core/src/herdr.rs` adds only `Far::Notify`, its fixed `notify` argv mapping and the fourth allowlist test case. The prior three verbs retain their mappings and assertions.
- **Spec:** fixed inherited approval routing, child-close and incomplete-proposal refusals, missing Tab traversal and the double Timeline Tab advance. Disabled Keep stays out of the focus order. The stale ticket section cannot authorize a write. No local repository is opened to service a far action.
- **Risk:** reservations precede effects; owner and notify digests are distinct. The work version intentionally invalidates a preview or Undo even on an unrelated ticket edit. Window ownership of Undo is a presentation constraint, not a separate authenticated window identity on the wire. Unknown publication can remain pending indefinitely. Notice delivery is conservative: a failed or uncertain attempt does not automatically repaste. Incomplete GitHub listings suppress ready notices rather than treating missing evidence as no branch pulls.

## Not verified

No actual work_mac, desktop daemon, GitHub network, process-kill fault injection or Mac interaction tests. The suite does not prove every owner-link destination against live records or visual parity for every failure state. Far ready delivery does not replicate the local timed retry schedule for proven refusal. The fake delivery test covers the guarded command and replay, not an end-to-end OS alert. Pull outcome notices are deliberately deferred to docket-4bo.17.

## Try it

After the coordinator installs matching builds, on **work_mac** select a disposable project with exactly two complete, ready, unapproved tasks and no running builds → **Decisions → Work approvals → Approve all ready** → verify precisely those two IDs → **Confirm** → **Undo** on the work_mac receipt. Both IDs should return to the ready list and Local should be unchanged. No browser, preview unit, database, walkthrough or recording applies to this native window.
