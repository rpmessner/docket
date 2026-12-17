# docket-lqi.30 — Linux candidate, Mac verification pending

Merged `208119542c109f26312bb54967a7b2cca3d544a8` cleanly. Head `ae4f4c0e1efa586263a2eea69940f933583a7911` on `fix/docket-lqi.30-mac-issue-chat`. No product launch change or production timeout increase.

## Changes and evidence

- `85f4e489`: The isolated runner sets PATH to the fixture directory and `/usr/bin`. macOS has `/bin/cat`. Without `cat`, the fake launcher compared the root with an empty string and exited 2, which correctly produced the install/update message. The fake `hc get t7` also needed the root. Both now use `/bin/cat`; the test shadows bare `cat` with exit 127. This is a fixture failure, not evidence of a broken Mac app.
- `1f4eb879`: Focus re-reads Herdr before invoking the launcher. Delaying the live `get t99` by 850 ms on each attempt exhausted the 500/750 ms reads, so the identity check refused to launch. The following reload obscured the error. Reproduced the exact two start lines with no pinned focus line. This proves a Linux failure mechanism, not that the single Mac flake necessarily timed out. Direct pinned test recorders now use the existing scan deadline instead of per-command retries. The first Focus check delays the recorder and verifies it completed; both widths still require the exact three calls. Real clients and Mac preflight fixtures retain the retry policy. No change to lqi.28 warm-up.
- Symlinked TMPDIR alone passed both baseline tests. Injecting missing `cat` and slow reads before the fixes failed both focused tests (exit 101). Afterward both passed, also in three concurrent runs on one CPU with symlinked TMPDIR (6/6). Main checkout `docket check`: valid, no errors, unrelated claim warnings.

## Review notes

Against `1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497`:
- Standards: no findings. Existing fixture isolation and absolute system tool convention; no new lint exceptions.
- Spec: Linux regression checks pass. Mac check below outstanding. No UI change.
- Risk: direct recorder tests share the change, including history reads, and remain bounded by their scan deadlines. The pinned Mac retry test `mac_snapshots_probe_once_and_recheck_on_refresh` passed. No public API, record, wire or config change. No Critical or Important findings.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 658 passed, 0 failed. `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (1103 tests, 0 expectations)`; Python 10 and 29 tests OK. Clean worktree. No child terminals started.

## Remaining work — work_mac

Verify `git rev-parse HEAD` is `ae4f4c0e1efa586263a2eea69940f933583a7911`. Run `cargo test --locked -p docket-window --lib input_tests::chat::issue_chat -- --exact` alone, then three ordinary `scripts/mac/check.sh --full` runs under normal load. Capture both window test results on each run. No Mac pass claimed.
