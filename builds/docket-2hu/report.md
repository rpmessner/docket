# Report: docket-2hu

Branch `fix/docket-2hu-footer-menus`, worktree `~/dev/utils/footermenus`.
Commits: `df0d00d3` (fix + tests), `9c72a964` (merge of `origin/feat/docket-dnc.37.3-split-desk`, tip `aac3ae3a`, requested by coordinator before the final gate). Nothing pushed, no PR opened.

## What changed
- Reproduced first with window input tests: Build limit stayed open after an outside click, did not close on Escape, and the card behind was still reachable. The inside `+` test passed on the tip.
- `crates/docket-window/src/builds.rs`: the limit FSM gets a `Dismiss` event (`Open + Dismiss => Closed`, `Closed + Dismiss` refused). New `Edges` records trigger and panel bounds with canvas probes, as the Check-ins popover already does. `footer_menu_press` closes whichever footer menu is open on an outside press and stops propagation, so the card behind is not acted on. `limits_key` closes the menu on Escape.
- `view.rs`: the window capture monitor calls `footer_menu_press` in place of the old Check-ins-only close; `limits_key` is registered beside `checkins_key`. One shared path for both menus.
- `machines/work.rs`: `dismiss_limits` for the remote (machine) limit menu.
- `lib.rs`: `limit_edges` field.
- Tests: `input_tests/footer_menus.rs` (outside click with card not acted on, Escape, inside `+` stays open and changes value, trigger press closes its own menu once). `input_tests/checkins.rs`: new outside-click-does-not-act test; the existing mutual-exclusion test updated for the new rule (below).

## Behaviour change to note
A press on another footer control while a menu is open now only closes the menu; the control behind is not used. Example: with Check-ins open, clicking Set build limit closes Check-ins and a second click opens the limit menu. This is the ticket's rule ("closes without acting on what's behind it"). The old test asserted the opposite and was updated.

## Evidence
- Focused: `cargo test -p docket-window -- footer_menus checkins menu` → 45 passed (before the merge).
- Before fix: `build_limit_outside_click...` and `build_limit_escape...` failed; inside `+` passed.
- `cargo fmt --all --check` clean; `cargo clippy -p docket-window --all-targets --all-features --locked` no warnings.
- Final gate, shared lock, from main checkout, at `9c72a964`:
  `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-2hu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  → `check_gate docket-2hu: ok`, `gates fix/docket-2hu-footer-menus: ok`, exit 0.
  Log: /tmp/docket-2hu-gate2.log. Earlier pass at `df0d00d3`: /tmp/docket-2hu-gate1.log.

## Review notes
- Standards: fmt and clippy clean; one clippy-style nit fixed (qualified `Pixels`). State machine updated with the new event; both new pairs declared. No new mechanism: reuses the Check-ins capture-monitor approach.
- Spec: outside click closes without acting; Escape closes; inside `+` stays open and changes value; trigger toggles its own menu; Check-ins behaves the same. Covered by the tests above.
- Risk: no persistence, wire format, public API or config change. Concurrency: canvas probes write bounds during paint, same as the existing Check-ins probes. The merge brought in PR 378/379 changes; the gate covers the combined tree.
- Open (not fixed):
  1. Escape does not return focus to the Build limit trigger (Check-ins does). Not in the ticket; candidate for a follow-up ticket.
  2. The remote (machine) limit menu's outside-close path is covered by code and the shared gate, but has no window test of its own.
  3. The merge commit `9c72a964` brings in other branches' files (tickets, builds docs); the coordinator should review it as part of publish.

## Try it
Not applicable: docket is a native GPUI window, `devserve ls --json` lists no units or previews for this repo, and the brief has no browser checks. No preview server started, no walkthrough written. Window tests are the evidence.

## Terminals and sessions
No `hc run` terminals started and no child sessions launched by this build. Nothing to `hc kill`.
