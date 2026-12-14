# docket-ds5 — Coordinator link

Branch `feat/docket-ds5-coordinator-link`, base `ba3764c57e4db6c0acf7042846f60e53bf49db14`. Clean checkout. No push, PR or install.

- `1e65c3c` ticket first
- `3ccc4c5` live links, send preflights, status, hover and label choice
- `c7440d9` launch config, Start flow, Go entry check, tests and README
- `d6c3e12` distinguish delivery trouble from pickup delays; guard unlocated sessions

## Try it

Run `target/debug/docket ui` from this worktree (rebuilt without probe controls). Hover a repo for the name and source; the selected repo also shows the name beside Builds. Open Decisions → Go. A single independent agent connects without a label, per t1’s confirmation of 22c. With several candidates, Use this one sets `role=coordinator` first, then removes competing labels. Without agents, Go explains when no launcher is configured. Set top-level `coordinator_start` to the executable path, or use `[coordinator_starts]` keyed by configured checkout path. Only click Start if you intend to run that program. The skills launcher starts real Claude. See README → Start a coordinator.

## Standards

State-machine skeleton: `crates/docket-core/src/coordinator/link.rs` projects each fresh observation from any state into Connected, Choose, Trouble, None or Offline. Only None + Start yields Launch; only Choose + Select yields Label. `crates/docket-window/src/connection/start.rs`: Idle/Failed/Appeared + Click → Starting/Run; Starting refuses Click, Seen → Appeared/CatchUp, Error → Failed/Explain. In-flight requests are keyed by main checkout. The existing receipt table still owns batching, retries and uncertain sends. No schema, lint or protected-file changes.

## Spec

None requires a successful Herdr listing and live-terminal reads, a resolved Git main checkout, no live route (including a verified config fallback), and no candidate with canonical launch or foreground cwd equal to that main checkout. A linked checkout resolves to its main checkout; sibling worktrees, subdirectories and the enclosing directory are not themselves that root. Candidates include a coordinator label, any reported agent status regardless of parent/ticket, or a foreground claude, claude-code, pi, codex, gemini or opencode before status. Ordinary shells aren't agents. Unlocated candidates without an absolute cwd block Start. Failed reads never mean None. Live routes prefer label, sole independent foreground agent, then verified repo/global hints; ambiguity stops fallback. Unavailable hints are named. Refresh every 3 seconds, on opening Go before exposing Start, at click and before sends.

All ten adjacent `cl-{connected,choose,none,unset,offline}-{658,1198}.png` captures came from the approved scratch-only probe build on silent workspace 15. `none` has the button, `unset` has no command. The probe mapped `ui send next` to ShowGo and `previous` to the button's exact `Shell::start_coordinator` handler (`connection.rs:152` → `connection/start.rs:114`), gated by scratch repo and runtime. Reverted before gate. GPUI tests exercise actual button clicks. The final pass added the Go-entry freshness check and tightened classification after captures.

## Risk and evidence

Scratch repo orchard, one ready approval fruit-lwc. Launcher recorded parent PID 1044151, executable `target/debug/docket`, stdin tty false. Scratch PATH wrapper restored the real runtime before executing hc and restricted access to probe terminals. From the window, a stand-in used `hc run --bg --outlive-parent --json` with the coordinator label and a Python stdin reader reporting working. Herdr found t14f. `hc read` showed exactly one `received [docket] ready: fruit-lwc`, still once on recheck. Adding t14g externally yielded Choose without restart. Real hc label set/removal separately verified on t13t. Removed all probe terminals and wrapper, closed the scratch window. Final Hyprland PID/runtime check found only a non-scratch window (1214002, `/run/user/1000`).

The real script uses the same noninteractive subprocess and hc launch mechanism, so no parent TTY appears necessary. Did not run Claude, pi, the real script, focus or trust prompts. The 15-second confirmation bound starts after the configured command exits; a hung command stays Starting. Herdr discovery and external launch aren't atomic across independent processes. The window rechecks before launch and rejects a second click, but another process could still race that last read. The recording tests prove refusal on an intervening session, offline safety, label movement, stale hints, failure, success, one catch-up and uncertain delivery. No timed-out real launch attempted.

## Verification

`scripts/gate.sh` exited 0 after probe removal; 190 window tests passed. `docket check` valid, existing stale closed docket-b1n Go warning only. `git diff --check ba3764c...HEAD` clean. Gate tail:

```
text guard ok (323 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.244s

OK
```
