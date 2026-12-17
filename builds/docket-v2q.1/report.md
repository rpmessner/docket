# docket-v2q.1 — Far Board for small projects

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 035a02b5d4e312dd4367ebe8b3b426f0e3dd16dd

## Summary

A single far project now uses the shared overview even with just one tile. Tasks without an epic show under No epic. With no tiles, Local shows its zero-count lane headings, filters and “No open work.” Far now does the same, without a search box. A failed read keeps the warning rather than claiming the project is empty. The old results path still serves All projects when none of its projects have three identified tiles.

Commit `035a02b5d4e312dd4367ebe8b3b426f0e3dd16dd` on `fix/docket-v2q.1-far-board-few-epics`. Worktree clean. No push.

## Evidence

`evidence/manifest.json` has eight changes and 24 verified PNGs: empty, 0, 1 and 2 epics at 658 and 1198, each before, after and Local. GPUI Request::Shot used invented data. The regression test first failed at empty/658 because Search tickets was visible. It now covers tile → remote card → Epic map and clearing the blocked filter on empty boards.

All eight after/Local Board crops matched byte for byte in RGBA, and every before differed. At 658: 646×900 at x=6, y=185 Local / 217 far. At 1198: 764×900 at x=6, y=58 Local / 90 far. The 32 px offset accounts for the machine notice. All eight full Local PNGs matched their pre-change bytes. Comparison script: `.pi/compare.py` in the build worktree.

## Review notes

Reviewed `8231333585d7a0eda8b82ee639f8e8f96e7611d2...HEAD` in session.

- Standards: reused the overview machine and shared lane and notice helpers. Fixed the unused receiver Clippy flagged in board.rs. No open findings.
- Spec: the existing beta test cloned childless epics and expected a raw ticket on Board. Updated that assertion to Local’s empty state, retaining the List and All projects checks. Single-project captures match. No open findings.
- Risk: no persistence, public API, wire, config or concurrency changes. Local parity verified above. No live SSH or second machine tested. Recheck No epic after integrating docket-q2i; this branch did not change overview.rs.

## Verification and remaining work

20 machine tests passed with captures enabled. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 (`.pi/gate-final.log`): 632 window tests passed, text guard ok (1066 tests, 0 expectations), Python 10 and 23 tests OK. Main checkout `docket check`: valid, no errors. `git diff --check` clean. No scratch windows or terminals started. Coordinator owns integration and publication.

## Try it

Compare `evidence/after-far-board-0-658.png` with `evidence/local-far-board-0-658.png`: one No epic row with 3 Ready. At `after-far-board-2-1198.png`, expect two active epics, 5 Ready and 2 Building. On an empty project try Blocked only → Clear filters to return to “No open work.” Native GPUI, not a browser preview: no unit, URL, database, walkthrough or video. To regenerate the fixtures and shots from the worktree, create a fresh output directory and set DOCKET_LAYOUT_SHOTS to its absolute path:

```sh
mkdir -p .pi/replay
nice -n 19 env DOCKET_LAYOUT_SHOTS="$PWD/.pi/replay" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked studio_layout
```
