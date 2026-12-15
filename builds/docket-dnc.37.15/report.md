# docket-dnc.37.15 — window history

Branch `feat/docket-dnc.37.15-history`, base `fe937dd5061a5f47bdc7c907147437e74f3622e7`. Clean worktree, no push or PR.

- `fa5caa8` supplied ticket
- `5ed1363` history, input, wire state, rendered coverage
- `9a8a650` keyboard focus, question ordering, epic checks and regression tests

One 200-place, in-memory history per Shell, keyed by checkout path. Navigation freezes the departing pane offsets, including List, Go, graph camera and Timeline viewport. Compound clicks resolve to one place. Close/Escape still use their original routes. `ui state` adds `history_length` and zero-based `history_position`. `GoBack` and `GoForward` are navigation records, not commands to replay. No new controls.

## Tables

The state-machine-skeleton principle put branching in `crates/docket-window/src/history.rs` (`docket_fsm::machine!`). State derives from the cursor, not a second stored flag.

| State | Visit | GoBack | GoForward | ToTip (last forward) |
| --- | --- | --- | --- | --- |
| AtTip | append → AtTip | earlier → Back | refuse | refuse |
| Back | truncate, append → AtTip | earlier → Back | later → Back | later → AtTip |

Identical destinations do not append. A move requires a valid target in that direction. The existing navigation and desk tables handle Switch, finder and decision selection, ticket/document opening, focus, reading and current width. No write events are used for restore. The parallel Backlog branch needs its finder event in `restore_entry` and in visit classification in `control.rs`.

## Try it

Use the built `target/debug/docket ui` with an isolated scratch config containing two repos and isolated XDG runtime/state dirs. Use the same environment for `target/debug/docket ui state`.

1. Choose Timeline, open a ticket, scroll, Close, switch repos. Press mouse Back twice: the first repo returns, then the reader at its scroll position. Forward twice retraces the route.
2. Alt+Left, then select a different tab. Alt+Right should no longer go to the second repo. Check the cursor and length in `ui state`.
3. In a focused answer field Alt+Left moves the caret instead. Switch repos and use mouse Back: the draft remains.

## Verification and limits

Locked GPUI 0.3.0 maps BTN_SIDE/BACK and BTN_EXTRA/FORWARD to `MouseButton::Navigate`. On the final debug binary a private Wayland relay passed synthetic `wl_pointer.button` press/release pairs 275 and 276 to the scratch client's actual surface on silent workspace 15. Wire `(screen, position, length)` was `(Timeline,1,2) → (Dashboard,0,2) → (Timeline,1,2)`. Journal PID 311019 logged `GoBack` and `GoForward`. This tests the native Wayland decoder through the window, not physical mouse hardware or compositor bindings. No real repo actions.

Scratch incident: an early relay ran outside Hyprland's silent launch rule, so Hyprland attributed the window to the relay and mapped it on workspace 12. I terminated that scratch client immediately on detection, deleted its debug trace and launched the relay itself under the workspace 15 silent rule for subsequent checks. No scratch windows remain; the remaining docket PID 260460 did not match my XDG runtime. Scratch files removed.

## Review against base

- Standards: history table and TABLE test; no protected-file or lint changes.
- Spec: rendered tests exercise both inputs, branching, bound, repo changes, reader/Close, pull and question selection, document, missing question, scroll, draft and Go persistence. Review found Alt arrows resizing a focused divider and missing focus in narrow layouts; fixed and retested. Physical hardware and the not-yet-merged Backlog tab are unverified.
- Risk: the first narrow focus fix broke existing keyboard triage. Restored Timeline's focus handoff and verified `narrow_triage` alongside the history test. New wire fields default when absent. Go test reads the scratch repo after traversal and checks exactly two explicit write events.

`docket check` valid; `git diff --check fe937dd...HEAD` clean. `scripts/gate.sh` exited 0; 168 window tests passed, 0 failed. Gate excerpts:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (295 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.269s

OK
```
