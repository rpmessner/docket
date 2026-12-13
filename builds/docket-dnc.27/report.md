# docket-dnc.27 — answer notices

Branch `fix/docket-dnc.27-answer-notice`, commit `a9a15617e5740f1532edc2553c52771386affb42` on `670a0338e8bf130593131104e226415c9a6329a3`. Clean worktree, hook passed, not pushed.

## Cause and reproduction

The old `question/delivery.rs` returned false without sending unless `hc get` reported exactly `idle` or `working`. Resting Claude reports **done**: observed t1 live, status `claude-code/done`, foreground `claude`. On hc 0.1.23 `--if idle` against done exited 10 (nothing typed); `--if done` exited 2 (unsupported). Plain send reached my done terminal. Please raise support for atomic `--if done` (and `error`) upstream.

Base scratch window PID 2365998 saved all three answers. Real Herdr terminals running cat with OSC 7501 statuses showed the notices for working t4y and idle t4z, but no notice for done t4x (probe-q-54f026c95e58cc8c). Incident log: PID 2281662 recorded four Accept and one Choose without refusal at the five specified times, but no delivery results or historical target status. This reproduces the resting/mid-turn split; it cannot establish t1's exact state for each miss.

Separate false-negative: even without --wait, hc returned `started:false` after 5.202s idle and 5.203s done when no turn began (working: 0.202s). Saw the payload on screen AND a timeout logged at the old 5s deadline. Timeout alone does not prove a missed paste.

## Changes

Guarded full text for idle/working. Per coordinator, done/error require matching live terminal identity and foreground agent (including claude-code/claude); only a fixed verb, validated question ID and `docket question show` pointer are sent. No free text. Blocked, silent, gone, mismatched or unknown targets fail closed. Seven-second send bound; no automatic retry. Window failures appear on card, in `notice_failed` and `ui events --summary`; CLI warns with reason after publication. Removed the pending-notice veto on subsequent responses; stale completions cannot update a different revision.

## Verification

- Scratch Git repo in `target/notice27/repo`, isolated XDG_STATE_HOME and XDG_CONFIG_HOME; XDG_RUNTIME_DIR unchanged throughout. Used PID-selected window after verifying state. Final window 2423561 via Hyprland DP-2 silent, closed. No real answers or test notices to t1. Scratch terminal cleanup handed to coordinator after safety hook rejected terminal removal.
- Window → real hc → scratch terminal screen, verified with `hc read`: working t4y probe-q-8a84d64f558d20ef and idle t4z probe-q-4ed25c98138624e0 both received `answered "accept"`, `reopened`, `needs evidence`; done t54 probe-q-6b535af3410ec8b4 received all three with fixed pointers only. No failure events for the nine. Blocked t55 and silent t4t got nothing; log and summary gave `agent blocked` and `no agent in terminal`. Screenshot `target/notice27/fail.png` confirms failure receipt and Resend. These were OSC-reporting stand-ins, not child agents. Final window binary preceded only a malformed-JSON error-source preservation change, covered by the final build gate.
- Regression tests red before fix (done left prior message untouched; pending notice rejected next response), green after. Hostile text retained on disk but absent from exact done argv; invalid IDs refused before hc. Window test verifies saved answer before delivery, timeout logged without answer text.
- `docket check` valid; `git diff --check` clean. `scripts/gate.sh` exit 0, 135 Rust tests, 9 Python tests. Tail (`target/notice27/gate4.log`):

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (133 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.232s

OK
```

## Review against base

**Standards:** no blocking findings. No lint exceptions, protected edits or new state transitions. **Spec:** publication remains authoritative; the matrix and both failure surfaces verified. **Risk:** `delivery.rs` done/error get→send is not atomic; an exit or status change could redirect the fixed line. No answer data in it (exact argv test passed). An unusual foreground program name can refuse delivery. A long draft may exceed the bound, so check before manually resending. Rapid successive notices can finish out of order; read the file for current status. The CLI still waits for the bounded result after saving; the window sends off-thread. Real Claude turn consumption, error-state behavior in a live agent and individual historical causes remain unproven. No upstream changes or publication attempted.
