# Far ticket views — docket-4bo.15

**Protected edit authorized by t1fx:** `fb6ae1f` moves the existing optional rustix feature from window to client in `crates/docket-platform/Cargo.toml` and exposes the existing descriptor-walk opener for headless Unix clients in `src/lib.rs`. No new packages, lock changes, weaker opener or guard change. No guard refusal.

Tickets: docket-4bo.15

Design: docket-4bo.15 docket-q-f65c49d697ae97a3 a3b184cfe0d50d3e68c87a50ea45363615891cf07b679670fa544cc1b51157ee In the machine strip

Head `601530865af31359dd54d4c106a0347d128818d3` on `feat/docket-4bo.15-far-ticket-views`, clean. Not published, installed or tried against a real machine. The coordinator owns trial, publication and ticket closure.

Visual change: docket-4bo.15/reader-658: the narrow ticket reader replaces the results, with source, Read only and age in the machine strip.

Visual change: docket-4bo.15/reader-1198: List and reader sit side by side with a document link and no ticket actions.

Visual change: docket-4bo.15/board-1198: Board groups eight tickets by project and work state under Tickets.

Visual change: docket-4bo.15/stale-1198: a failed section keeps the last good rows, changes the age colour and offers Retry.

| Change | Before | After |
| --- | --- | --- |
| docket-4bo.15/reader-658 | ![before](evidence/reader-658/reader-658-before.png) | ![after](evidence/reader-658/reader-658-after.png) |
| docket-4bo.15/reader-1198 | ![before](evidence/reader-1198/reader-1198-before.png) | ![after](evidence/reader-1198/reader-1198-after.png) |
| docket-4bo.15/board-1198 | ![before](evidence/board-1198/board-1198-before.png) | ![after](evidence/board-1198/board-1198-after.png) |
| docket-4bo.15/stale-1198 | ![before](evidence/stale-1198/stale-1198-before.png) | ![after](evidence/stale-1198/stale-1198-after.png) |

Before: the actual far Pull requests screen before adding Tickets (`target/study4`, round 2). After: clicks through the production views after both merges (`target/far-final`), not the mockups. Same native GPUI offscreen path, synthetic alpha/beta fixture, All projects, 820 px high at 2×. Verified all eight evidence dimensions and all 16 distinct images in [design.html](design.html).

## Changes

- `eda903d` initial Herdr look merge, retaining the version-aware pull verdict. `7f956bf` merged the rework at `ac36971`; `509acc6` merged split desk at `c2ec924`. `077ff4e` merged the local look at `74467a6`; `6015308` merged `56a19c0`, including integration through #193 (`bcebcda`). Neither merge required manual resolution.
- `8e003a1` adds opt-in ticket reads and version-bound text details to the existing snapshot command. Tracked projects only. The far CLI checks store, checkout, ticket, listing and opened content. Watch projects never contribute tickets. No new write command.
- `46f7e2e`, `bdc6b2f` implement the selected strip, read-only Board, List, Graph, Timeline, Backlog, drawer and documents. Pins, search and history belong to the Herdr core/session identity; search stays in memory. Graph uses far epic layers; Timeline uses the local track renderer with far dates. `34aec63` propagates fixture decode errors.
- Shared overlaps: `docket-window/src/{list.rs,timeline/view.rs,input_tests/machines.rs,machines.rs,machines/*}`, `docket-core/src/{herdr.rs,remote.rs}`, `docket-cli/{src/remote.rs,tests/remote.rs}`, platform files above and `docs/specs/remote.md`. Pull colour conflict in the initial merge only. No changes to owner approval policy or local ticket actions.

## Try it

Native GPUI. No preview service, browser, database, seed, walkthrough or video. No scratch windows, terminals or child agents started. From this worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_MACHINE_SHOTS="$shots" cargo test -p docket-window --lib --locked far_ticket_views
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test remote
```

The first produces six `offscreen-fixture-*-after.png` captures. For the owner trial with matching CLIs: select work_mac → Tickets → All projects, open List, search and select a ticket, then open a document. Switch to Local and return. Try Alt+Left and Alt+Right. Expect the same search and project on return, and no ticket mutation controls. Test Retry during a read failure. No real far contact during this build.

## Review against 1390333a9c64dd49208908f6bcb0ff9200cd7286

- Standards: fixed excessive screen-function length by separating the strip and body. First gate caught an unwrap in the test reply decoder; fixed and reran. No new lint exceptions. Reviewed slice changes separately from unrelated incoming branch work.
- Spec: fixed project switching dropping the active finder and the stale section showing Refresh instead of Retry. Rendered tests visit all five finders, both projects, All projects, search, history, machine switching and document navigation at both widths. Older or failed reads do not become successful empty lists.
- Risk: fixed reuse of last-good sections across a store change, late document replies after link invalidation, and query persistence. Tests cover identity replacement, old replies, session isolation, store mismatch, unlisted names, changed document bytes, watch-only scope and fake Herdr command routing. All five headless protected-read tests passed, including directory swaps. No open Critical or Important findings for this slice.

Remaining: owner trial and real-world timing. Text documents only (UTF-8, 1 MiB); links stay inert, no local path fallback. The existing 8 MB reply ceiling still applies; no paging. These are read-only views, not local editing, graph gesture or timeline triage parity. No claim about real network performance or macOS execution.

## Verification

`git diff --check 1390333...HEAD` clean. Main checkout `docket check`: valid, no errors, 8 existing warnings. Prior headless remote integration: 8 passed. Prior focused machine tests: 14 passed. On `6015308`, `far_ticket_views` passed again. ImageMagick `compare -metric AE` found zero changed pixels in all six 658/1198 captures under `target/recheck-56a` versus `target/far-final`, so the approved evidence files are unchanged. Full gate exited 0 for tree `d1f40ab4f3c1a6eef47a1fca3e478c0f59c6f5e2`, verified identical to HEAD. 375 window tests passed. Log `target/4bo15-gate-6015308.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (684 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.250s

OK
```
