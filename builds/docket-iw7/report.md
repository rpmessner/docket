# Report: docket-iw7 — Chat about this reports "Could not focus the chat" when the chat did start

Status: complete on `fix/docket-iw7-chat-focus` at HEAD `b9382b42`. Not pushed, no PR, no merge.

## What changed
Files: `crates/docket-window/src/issue_chat.rs`, `crates/docket-window/src/input_tests/chat.rs`.

- `focus` (runs on the background thread, never the UI thread) now retries `herdr-app do agent.focus --terminal <address>` while it exits 1 ("no running terminal", a terminal Herdr hasn't adopted yet). Bounded wait: 5 s, 200 ms pause between attempts.
- Any other outcome (success, spawn error, timeout, other exit codes) is handled as before: success returns at once; a real failure returns the same error text, `Could not focus the chat. Open Herdr and try again.`, immediately.
- Pure seam `focus_until(wait, pause, attempt)` with an `Attempt { Focused, NotAdopted, Failed }` enum, so the policy is unit-tested without Herdr.
- Window test `input_tests::chat::issue_chat`: the `herdr-app` stub now refuses (exit 1) the first focus call, then succeeds. Expected call log gained one focus line.

## Commits (branch `fix/docket-iw7-chat-focus`)
- `02c805ab` fix(docket-iw7): retry chat focus until Herdr adopts a fresh terminal
- `0d2ed97b` fix(docket-iw7): satisfy clippy disallowed types and arithmetic lints (first gate run failed on `Cell` and `Instant + Duration` under the workspace lints; fixed with `checked_add` (fails closed on overflow) and `Vec` counters)
- `3b726340` Merge commit 'b092a32d' (PR 367, per coordinator)
- `b9382b42` Merge commit '453743d6' (PR 368, per coordinator). Both merges clean, no conflicts.

## Evidence
**Reproduction (real Herdr, before the fix):** started fresh scratch terminals with `hc run --bg --label ticket=docket-iw7 --label scratch=1` and polled `herdr-app do agent.focus --terminal <addr>` every 100 ms:
- run 1 (`t2vz`): first focus ok after 116 ms (1 try)
- run 2 (`t2w0`): first ok after 447 ms (4 tries)
- run 3 (`t2w1`): first ok after 533 ms (5 tries)
- An immediate focus on a new terminal returned exit 1, `{"error": "no running terminal \"…\""}`.
So a fresh terminal isn't focusable for roughly 100–550 ms, and the window's single call lands in that gap. All four probe terminals were stopped with `hc kill` (state `finished`, reason `killed`): `t2vy`, `t2vz`, `t2w0`, `t2w1`.

**Tests (red then green):**
- Red: the three new `issue_chat::tests` failed to compile against the missing seam (`cannot find function focus_until`).
- Green: `cargo test -p docket-window --lib chat` → 11 passed, including `focus_waits_for_a_fresh_terminal_to_be_adopted`, `focus_gives_up_after_the_bounded_wait`, `focus_does_not_retry_a_real_failure`, and `input_tests::chat::issue_chat`.
- Mutation check: disabling the retry (`NotAdopted if false && …`) makes `input_tests::chat::issue_chat` fail with `missing Open chat` and the visible error "Could not focus the chat. Open Herdr and try again." beside "Retry chat". Retry restored, file verified.

**Not done:** a post-fix press of "Chat about this" against the real window (see Remaining).

## Review (code-review, in-session, Standards / Spec / Risk)
- Standards: fmt clean; clippy clean (`-D warnings` via gate); no `#[allow]`; `Cell` avoided per `disallowed_types`. Fixed: blank line between tests; clippy findings (see commit `0d2ed97b`).
- Spec: ticket's requirement "show the error only when focusing really fails" is met: exit 1 retries up to the bound, the rest fails at once. The "Retry chat" button path still shows the same text. The ticket's window-test requirement ("focus that fails at first and then succeeds") is covered by the stub change.
- Risk:
  - Concurrency: the sleep happens in `background_spawn`, not the UI thread. OK.
  - Wire formats, persistence, public APIs, shared config: none changed.
  - Worst-case latency: 5 s retry budget plus one attempt's own 5 s command timeout, so up to ~10 s before the error if Herdr hangs at the boundary. Bounded; the UI shows "Starting chat…" meanwhile. Accepted; open, not Critical.
  - Exit code 1 also covers any other Herdr exit 1 (e.g. Herdr closed, if it uses 1). Those retry for the full 5 s then show the same error, so the "Herdr closed" case is correct but slower. I could not verify the exit code for "Herdr closed" without quitting Herdr (forbidden), so this is unverified.
- Findings open: none Critical or Important.

## Gates
Final gate under the shared lock, at HEAD `b9382b42`, run from the main checkout:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-iw7 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
→ check_gate docket-iw7: ok / gates fix/docket-iw7-chat-focus: ok   (exit 0)
```
Log: `builds/docket-iw7/evidence/final-gate.log`.

Per-command record at `b9382b42` (`--gate` in order; each passed, exit 0; log `builds/docket-iw7/evidence/gate-commands.log`):
1. `command /usr/sbin/mise exec -- cargo fmt --all --check`
2. `CARGO_BUILD_JOBS=3 CARGO_BUILD_WARNINGS=deny command /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked`
3. `RUST_TEST_THREADS=3 INSTA_UPDATE=no CARGO_BUILD_JOBS=3 command /usr/sbin/mise exec -- cargo test --workspace --locked`
4. `command /usr/sbin/mise exec -- cargo deny --locked check`
5. `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml`
6. `scripts/guard-text.sh`
7. `python3 -m unittest discover -s scripts -p 'test_*.py'`

Earlier gate attempts that failed and were fixed: `gate-fail-1.log` (clippy disallowed types and arithmetic, fixed in `0d2ed97b`). The per-command record's first try failed only because my `env` wrapper cannot exec the `command` builtin; fixed by using plain shell assignments.

## Try it
No user-facing change beyond the bug fix: ticket `Visual change: No`, brief `Browser checks: None`. No preview server, walkthrough or screenshots. Nothing to try.

## Remaining work
- Post-fix check against the real window: press "Chat about this" on an open ticket with no chat, 10 times, on Linux. Not run; I only verified the retry against real Herdr timing (above) and in tests. Needs your call on whether to do the 10-press run here.
- work_mac case: the ticket asks to check it. This path (`issue_chat.rs`) is local only (`herdr-app` on this machine), so the remote case isn't covered by this change. Unverified; may need a separate ticket if the owner still sees it on work_mac.
- Exit-code assumption for "Herdr closed" (see Risk above). Unverified.
- No discovered work to file beyond the work_mac item (not creating tickets here).

## Notes
- Scratch terminals: none left running (`hc ls` shows no live `ticket=docket-iw7` terminals).
- No child agents started.
- Ticket status unchanged.
