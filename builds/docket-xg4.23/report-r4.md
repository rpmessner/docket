# Build report: docket-xg4.23 (Round 4)

**Ticket**: `docket-xg4.23` — Shared styles from the visual system spec  
**Design**: `docket-xg4.23 docket-q-d297b184a5c845f9 b9c12479d6eb798f64844605a8028e16999a76aaaca3fb034c6c69a1b82f0fa0 Ring and slash`  
**Branch / Worktree**: `feat/docket-xg4.23-shared-styles` in `~/dev/utils/docket-sharedstyles`  
**Integration tip merged**: `1d894a5db319efccf85f616f835f9c4c7dc1d0b2` (`origin/feat/docket-dnc.37.3-split-desk`)  
**HEAD**: `2b321f6aed57ee199814354f27920019e875e0a7`  
**Background processes / scratch sessions / scratch windows**: None running (verified via `manage_task list` and `hyprctl clients -j`; only user PID `2210669` on `XDG_RUNTIME_DIR=/run/user/1000`).

---

## What changed in Round 4

1. **Restored `docket-dnc.31`'s "humming factory" pulse ring with concentric geometry (`crates/docket-window/src/graph.rs`, commit `2b321f6a`)**
   - Restored `.when(card.sample.light > 0, ...)` on Graph node state marks, driving ring opacity from `card.sample.light` (`Motion::Running` / `Motion::Waiting` / `Motion::Settle`).
   - Replaced the old dot-era coordinates (`top(-unit(3)), left(-unit(3)), size(unit(14))`) with integer geometry derived directly from the new mark size: `pulse_pad = 3`, `ring_len = mark_len + 6`, `top(-3)`, `left(-3)` (zero floating-point arithmetic), plus a minimum `5px` gap (`unit(6).max(px(5.))`) in `meta` so the outer pulse ring stays clear of the monospace ticket ID at every zoom level.
   - Added test hit target `node <id> pulse` on the pulse ring.

2. **Adjusted rendered regression test (`crates/docket-window/src/input_tests/visual_system.rs`, commit `2b321f6a`)**
   - Updated `graph_node_marks_clear_ids_and_pulse_ring_is_concentric`:
     - With `light = 0` (`harb-1.1` Closed, `harb-1.4` and `harb-1.5` Blocked): asserts no pulse ring is rendered (`!s.visible("node <id> pulse")`), `mark.right() < id_box.left()`, and pixels outside `mark` stay clean `t.surface`.
     - With `light > 0` (`harb-1.2` Building, `harb-1.3` and `harb-1.6` approved Ready): asserts `node <id> pulse` is rendered, sits outside `mark` with equal concentric margins on all four sides (`left == right == top == bottom` within `0.5px`, `>= 2px`), stays inside the card bounds (`pulse.left() >= card.left()` and `pulse.top() >= card.top()`), clears the ticket ID (`pulse.right() < id_box.left()`), and never covers the hollow center of Ready's ring (`near_surface(cx, cy)`).
   - Added a full-width 100%-zoom pulse-on capture (`graph-pulse-1198-light.png`) in `visual_system_captures` (attached under `"extra"` on `docket-xg4.23/graph-pulls-1198-light`, keeping `manifest.json` strictly to the 7 approved changes).

*(Full visual-system scope from `docs/specs/visual-system.md` across all six screens remains unchanged from Rounds 2–3.)*

---

## Evidence

Captured: 1d894a5db319efccf85f616f835f9c4c7dc1d0b2 2b321f6aed57ee199814354f27920019e875e0a7

- **Evidence manifest**: `~/dev/utils/docket/builds/docket-xg4.23/evidence/manifest.json` (7 approved changes, 21 PNGs — all 7 Before PNGs captured at `1d894a5db319efccf85f616f835f9c4c7dc1d0b2` with unique SHA-256 hashes, all After + greyscale + pulse still freshly captured at `2b321f6aed57ee199814354f27920019e875e0a7`):
  1. `docket-xg4.23/all-projects-1198-dark` — `all-projects-1198-dark-before.png` / `all-projects-1198-dark-after.png` (+ extra `all-projects-grey.png`)
  2. `docket-xg4.23/board-reader-1198-dark` — `board-reader-1198-dark-before.png` / `board-reader-1198-dark-after.png` (+ extras `board-grey.png`, `reader-658-dark-before.png`, `reader-658-dark-after.png`)
  3. `docket-xg4.23/graph-pulls-1198-light` — `graph-pulls-1198-light-before.png` / `graph-pulls-1198-light-after.png` (+ extra `graph-pulse-1198-light.png`)
  4. `docket-xg4.23/list-658-light` — `list-658-light-before.png` / `list-658-light-after.png`
  5. `docket-xg4.23/list-pulls-1198-dark` — `list-pulls-1198-dark-before.png` / `list-pulls-1198-dark-after.png`
  6. `docket-xg4.23/shapes-graph-1198-dark` — `shapes-graph-1198-dark-before.png` / `shapes-graph-1198-dark-after.png` (+ extra `graph-grey.png`)
  7. `docket-xg4.23/shapes-list-1198-dark` — `shapes-list-1198-dark-before.png` / `shapes-list-1198-dark-after.png` (+ extra `list-grey.png`)
- **Extra pulse-on still**: `~/dev/utils/docket/builds/docket-xg4.23/evidence/graph-pulse-1198-light.png` (100% zoom, light theme; also visually verified at 3× zoom on `graph-pulls-1198-light-after.png` and `shapes-graph-1198-dark-after.png`): concentric pulse rings cleanly surround `harb-1.2` (spinner) and `harb-1.3`/`harb-1.6` (hollow rings) with equal margins, unclipped card borders, hollow interiors intact, and zero halo on `light = 0` nodes (`harb-1.1`, `harb-1.4`, `harb-1.5`).
- **Focused regression run** (wrapped in `timeout 600`):
  - `timeout 600 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- visual_system graph_input graph::tests graph::motion` — 25 passed, 0 failed.

---

## Review findings

- **Standards**: Clean. Integer-only pulse geometry (`pulse_pad: u16`, `ring_len = mark_len.saturating_add(6)`, `pulse_offset = f32::from(i16::try_from(pulse_pad).unwrap_or(3).saturating_neg())`) passes `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked` with zero warnings, zero `#[allow]`, and zero `#[expect]`.
- **Spec**: Clean. Restores `docket-dnc.31`'s humming-factory pulse without smudging `Ring and slash` shapes or breaking `graph_nodes_always_show_ticket_id_when_zoomed_out`.
- **Risk**: Clean. No persistence, wire-format, CLI API, or config schema changes.
- **Open**: None.

---

## Remaining work

None.

---

## Commits (first-parent from `20a275bb`)

- `e1bbd807` — `feat(docket-xg4.23): apply shared visual system with Ring and slash status marks`
- `a2382d37` — `refactor(docket-xg4.23): unify lane_title shapes, ticket_id helper, and waiting_count tests`
- `d838a801` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (c3af265c)`
- `1ac1e1d9` — `test(docket-xg4.23): make shapes-list-1198-dark capture full-width for distinct Before pair`
- `1e29fa94` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (67668606) and fix forge_boundary`
- `bd5943e2` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (83f57520)`
- `eaa503d0` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (06fdb36c)`
- `0482c83b` — `fix(docket-xg4.23): let waiting_count_zero inherit parent font size`
- `16786f05` — `fix(docket-xg4.23): remove overlapping legacy dot halo from Graph node state marks`
- `b9a8afa2` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (e29bed26)`
- `0b654c85` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (1d894a5d)`
- `2b321f6a` — `fix(docket-xg4.23): restore concentric docket-dnc.31 pulse ring around Graph state marks`

---

## Final gate

- **Command**:
  ```sh
  (cd "~/dev/utils/docket" && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.23 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
  ```
- **Passing HEAD**: `2b321f6aed57ee199814354f27920019e875e0a7` (base `1d894a5db319efccf85f616f835f9c4c7dc1d0b2`)
- **Output**:
  ```text
  check_gate docket-xg4.23: ok
  gates feat/docket-xg4.23-shared-styles: ok
  ```
- **Receipt**: `~/dev/utils/docket/builds/docket-xg4.23/gates.json` (`exit: 0`, recorded at `2026-12-18T16:59:19.999313+00:00`).

---

## Try it

- **Preview**: None (desktop GPUI window app; `Browser checks: None` in brief).
- **Verify locally**: From `~/dev/utils/docket-sharedstyles`, run `timeout 600 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- visual_system`, or inspect the 21 PNGs (including `graph-pulse-1198-light.png`) in `~/dev/utils/docket/builds/docket-xg4.23/evidence/`.
